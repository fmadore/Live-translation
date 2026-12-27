//! Thin dynamic loader for ONNX Runtime (v1.30.0 / C API >= 22) and Qualcomm's QNN Execution
//! Provider (`onnxruntime_providers_qnn.dll`).
//!
//! Loading through `libloading` keeps this crate free of any compile-time native SDK so every
//! target (Linux, macOS, Windows x64 and Windows ARM64) compiles, lints and unit-tests it. At
//! runtime on Windows ARM64, the helper locates `onnxruntime.dll` and `onnxruntime_providers_qnn.dll`
//! in `WHISPER_NPU_RUNTIME_DIR` (tests), `<exe_dir>/npu-runtime` (packaged), or `<exe_dir>`.
//! Telemetry is turned off before any session is created, and CPU fallback is disabled so a
//! missing or failing NPU always returns an error and lets the app fall back to whisper.cpp.

use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::{Path, PathBuf};
use std::ptr;

use helper_common::protocol::NO_USABLE_DEVICE;
use libloading::Library;

use crate::decoder::{CONTEXT, StepEngine, VOCAB_SIZE};
use crate::f16;
use crate::mel::{N_FRAMES, N_MELS};

const ORT_API_VERSION: u32 = 22;
const QNN_EP_NAME: &str = "QNNExecutionProvider";

// Verified slot indices in `struct OrtApi` (append-only C vtable in onnxruntime_c_api.h v1.30.0).
mod slot {
    pub const GET_ERROR_MESSAGE: usize = 2;
    pub const CREATE_ENV: usize = 3;
    pub const DISABLE_TELEMETRY_EVENTS: usize = 6;
    pub const CREATE_SESSION: usize = 7;
    pub const RUN: usize = 9;
    pub const CREATE_SESSION_OPTIONS: usize = 10;
    pub const SESSION_GET_INPUT_COUNT: usize = 30;
    pub const SESSION_GET_OUTPUT_COUNT: usize = 31;
    pub const SESSION_GET_INPUT_TYPE_INFO: usize = 33;
    pub const SESSION_GET_INPUT_NAME: usize = 36;
    pub const SESSION_GET_OUTPUT_NAME: usize = 37;
    pub const CREATE_TENSOR_WITH_DATA_AS_ORT_VALUE: usize = 49;
    pub const GET_TENSOR_MUTABLE_DATA: usize = 51;
    pub const CAST_TYPE_INFO_TO_TENSOR_INFO: usize = 55;
    pub const GET_TENSOR_ELEMENT_TYPE: usize = 60;
    pub const GET_DIMENSIONS_COUNT: usize = 61;
    pub const GET_DIMENSIONS: usize = 62;
    pub const GET_TENSOR_SHAPE_ELEMENT_COUNT: usize = 64;
    pub const GET_TENSOR_TYPE_AND_SHAPE: usize = 65;
    pub const CREATE_CPU_MEMORY_INFO: usize = 69;
    pub const ALLOCATOR_FREE: usize = 76;
    pub const GET_ALLOCATOR_WITH_DEFAULT_OPTIONS: usize = 78;
    pub const RELEASE_ENV: usize = 92;
    pub const RELEASE_STATUS: usize = 93;
    pub const RELEASE_MEMORY_INFO: usize = 94;
    pub const RELEASE_SESSION: usize = 95;
    pub const RELEASE_VALUE: usize = 96;
    pub const RELEASE_TYPE_INFO: usize = 98;
    pub const RELEASE_TENSOR_TYPE_AND_SHAPE_INFO: usize = 99;
    pub const RELEASE_SESSION_OPTIONS: usize = 100;
    pub const ADD_SESSION_CONFIG_ENTRY: usize = 130;
    pub const GET_KEY_VALUE: usize = 297;
    pub const REGISTER_EXECUTION_PROVIDER_LIBRARY: usize = 301;
    pub const GET_EP_DEVICES: usize = 303;
    pub const SESSION_OPTIONS_APPEND_EXECUTION_PROVIDER_V2: usize = 304;
    pub const HARDWARE_DEVICE_TYPE: usize = 307;
    pub const HARDWARE_DEVICE_VENDOR: usize = 309;
    pub const HARDWARE_DEVICE_METADATA: usize = 311;
    pub const EP_DEVICE_EP_NAME: usize = 312;
    pub const EP_DEVICE_DEVICE: usize = 316;
}

const ORT_LOGGING_LEVEL_ERROR: c_int = 3;
const ORT_ARENA_ALLOCATOR: c_int = 1;
const ORT_MEM_TYPE_DEFAULT: c_int = 0;

const ONNX_TENSOR_ELEMENT_DATA_TYPE_FLOAT: c_int = 1;
const ONNX_TENSOR_ELEMENT_DATA_TYPE_INT32: c_int = 6;
const ONNX_TENSOR_ELEMENT_DATA_TYPE_FLOAT16: c_int = 10;

const ORT_HARDWARE_DEVICE_TYPE_CPU: c_int = 0;
const ORT_HARDWARE_DEVICE_TYPE_NPU: c_int = 2;

#[repr(C)]
struct OrtApiBase {
    get_api: unsafe extern "system" fn(version: u32) -> *const *const c_void,
    get_version_string: unsafe extern "system" fn() -> *const c_char,
}

enum OrtStatus {}
enum OrtEnv {}
enum OrtSession {}
enum OrtSessionOptions {}
enum OrtRunOptions {}
enum OrtMemoryInfo {}
enum OrtValue {}
enum OrtTypeInfo {}
enum OrtTensorTypeAndShapeInfo {}
enum OrtAllocator {}
enum OrtEpDevice {}
enum OrtHardwareDevice {}
enum OrtKeyValuePairs {}

#[cfg(windows)]
type OrtChar = u16;
#[cfg(not(windows))]
type OrtChar = c_char;

#[cfg(windows)]
struct OrtPath(Vec<u16>);
#[cfg(not(windows))]
struct OrtPath(CString);

impl OrtPath {
    #[cfg(windows)]
    fn new(path: &Path) -> Result<Self, String> {
        use std::os::windows::ffi::OsStrExt;
        let wide: Vec<u16> = path
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        if wide[..wide.len() - 1].contains(&0) {
            return Err("Path contains an interior NUL character".into());
        }
        Ok(Self(wide))
    }

    #[cfg(not(windows))]
    fn new(path: &Path) -> Result<Self, String> {
        use std::os::unix::ffi::OsStrExt;
        CString::new(path.as_os_str().as_bytes())
            .map(Self)
            .map_err(|_| "Path contains an interior NUL character".to_owned())
    }

    fn as_ptr(&self) -> *const OrtChar {
        self.0.as_ptr()
    }

    #[cfg(test)]
    #[cfg(windows)]
    fn is_nul_terminated(&self) -> bool {
        self.0.last() == Some(&0)
    }

    #[cfg(test)]
    #[cfg(not(windows))]
    fn is_nul_terminated(&self) -> bool {
        self.0.as_bytes_with_nul().last() == Some(&0)
    }
}

#[derive(Clone, Copy)]
struct Api {
    vtable: *const *const c_void,
}

impl Api {
    /// Read function pointer at verified `slot` and transmute it to `F`.
    ///
    /// # Safety
    /// `slot` must match `F`'s exact signature in `struct OrtApi`.
    unsafe fn fn_at<F: Copy>(&self, idx: usize) -> F {
        // SAFETY: `vtable` points to ORT's static `OrtApi` function-pointer table whose slots
        // up to 316 exist for API version >= 22.
        let ptr = unsafe { *self.vtable.add(idx) };
        debug_assert!(!ptr.is_null(), "OrtApi slot {idx} is null");
        // SAFETY: every `OrtApi` entry is a function pointer matching `F`.
        unsafe { std::mem::transmute_copy(&ptr) }
    }

    fn check(&self, status: *mut OrtStatus) -> Result<(), String> {
        if status.is_null() {
            return Ok(());
        }
        // SAFETY: `status` is non-null and owned by us; read message then release it.
        let message = unsafe {
            let get_msg: unsafe extern "system" fn(*const OrtStatus) -> *const c_char =
                self.fn_at(slot::GET_ERROR_MESSAGE);
            let release: unsafe extern "system" fn(*mut OrtStatus) =
                self.fn_at(slot::RELEASE_STATUS);
            let raw = get_msg(status);
            let text = if raw.is_null() {
                "ONNX Runtime error".to_owned()
            } else {
                CStr::from_ptr(raw).to_string_lossy().into_owned()
            };
            release(status);
            text
        };
        Err(message)
    }

    fn create_env(&self) -> Result<OrtEnvHandle, String> {
        let mut env = ptr::null_mut();
        let name = c"whisper-npu";
        // SAFETY: `name` is valid NUL-terminated ASCII, `env` receives the new handle.
        let status = unsafe {
            let f: unsafe extern "system" fn(
                c_int,
                *const c_char,
                *mut *mut OrtEnv,
            ) -> *mut OrtStatus = self.fn_at(slot::CREATE_ENV);
            f(ORT_LOGGING_LEVEL_ERROR, name.as_ptr(), &mut env)
        };
        self.check(status)?;
        let handle = OrtEnvHandle {
            raw: env,
            api: *self,
        };
        // Turn telemetry off immediately on the new environment (Windows requires the API call
        // in addition to `ORT_DISABLE_TELEMETRY=1`).
        // SAFETY: `handle.raw` is a live `OrtEnv`.
        let status = unsafe {
            let f: unsafe extern "system" fn(*const OrtEnv) -> *mut OrtStatus =
                self.fn_at(slot::DISABLE_TELEMETRY_EVENTS);
            f(handle.raw)
        };
        self.check(status)?;
        Ok(handle)
    }

    fn register_ep_library(
        &self,
        env: &OrtEnvHandle,
        registration_name: &CStr,
        library_path: &Path,
    ) -> Result<(), String> {
        let wide = OrtPath::new(library_path)?;
        // SAFETY: `env.raw`, `registration_name`, and `wide` are valid for the call.
        let status = unsafe {
            let f: unsafe extern "system" fn(
                *mut OrtEnv,
                *const c_char,
                *const OrtChar,
            ) -> *mut OrtStatus = self.fn_at(slot::REGISTER_EXECUTION_PROVIDER_LIBRARY);
            f(env.raw, registration_name.as_ptr(), wide.as_ptr())
        };
        self.check(status)
    }

    fn find_qnn_device(
        &self,
        env: &OrtEnvHandle,
        allow_software: bool,
    ) -> Result<(*const OrtEpDevice, String), String> {
        let mut devices_ptr: *const *const OrtEpDevice = ptr::null();
        let mut count: usize = 0;
        // SAFETY: `env.raw` is live; ORT returns a borrowed slice owned by `env`.
        let status = unsafe {
            let f: unsafe extern "system" fn(
                *const OrtEnv,
                *mut *const *const OrtEpDevice,
                *mut usize,
            ) -> *mut OrtStatus = self.fn_at(slot::GET_EP_DEVICES);
            f(env.raw, &mut devices_ptr, &mut count)
        };
        self.check(status)?;

        let wanted_type = if allow_software {
            ORT_HARDWARE_DEVICE_TYPE_CPU
        } else {
            ORT_HARDWARE_DEVICE_TYPE_NPU
        };
        let ep_name_fn: unsafe extern "system" fn(*const OrtEpDevice) -> *const c_char =
            // SAFETY: verified slot signature.
            unsafe { self.fn_at(slot::EP_DEVICE_EP_NAME) };
        let ep_device_fn: unsafe extern "system" fn(*const OrtEpDevice) -> *const OrtHardwareDevice =
            // SAFETY: verified slot signature.
            unsafe { self.fn_at(slot::EP_DEVICE_DEVICE) };
        let hw_type_fn: unsafe extern "system" fn(*const OrtHardwareDevice) -> c_int =
            // SAFETY: verified slot signature.
            unsafe { self.fn_at(slot::HARDWARE_DEVICE_TYPE) };
        let hw_vendor_fn: unsafe extern "system" fn(*const OrtHardwareDevice) -> *const c_char =
            // SAFETY: verified slot signature.
            unsafe { self.fn_at(slot::HARDWARE_DEVICE_VENDOR) };
        let hw_meta_fn: unsafe extern "system" fn(
            *const OrtHardwareDevice,
        ) -> *const OrtKeyValuePairs =
            // SAFETY: verified slot signature.
            unsafe { self.fn_at(slot::HARDWARE_DEVICE_METADATA) };
        let kv_get_fn: unsafe extern "system" fn(
            *const OrtKeyValuePairs,
            *const c_char,
        ) -> *const c_char =
            // SAFETY: verified slot signature.
            unsafe { self.fn_at(slot::GET_KEY_VALUE) };

        let mut seen = Vec::new();
        for i in 0..count {
            // SAFETY: `i < count` within the array returned by `GetEpDevices`.
            let ep_dev = unsafe { *devices_ptr.add(i) };
            if ep_dev.is_null() {
                continue;
            }
            // SAFETY: `ep_dev` is a valid pointer returned by `GetEpDevices`.
            let ep_name = unsafe {
                let ptr = ep_name_fn(ep_dev);
                if ptr.is_null() {
                    ""
                } else {
                    CStr::from_ptr(ptr).to_str().unwrap_or("")
                }
            };
            if ep_name != QNN_EP_NAME {
                continue;
            }
            // SAFETY: `ep_dev` is valid; `hw` is borrowed from `env`.
            let hw = unsafe { ep_device_fn(ep_dev) };
            if hw.is_null() {
                continue;
            }
            // SAFETY: `hw` is non-null.
            let kind = unsafe { hw_type_fn(hw) };
            // SAFETY: `hw` is non-null; read optional Description / Vendor metadata.
            let label = unsafe {
                let meta = hw_meta_fn(hw);
                let desc = if meta.is_null() {
                    ptr::null()
                } else {
                    kv_get_fn(meta, c"Description".as_ptr())
                };
                let chosen = if !desc.is_null() {
                    desc
                } else {
                    hw_vendor_fn(hw)
                };
                if chosen.is_null() {
                    "Qualcomm Hexagon NPU".to_owned()
                } else {
                    let s = CStr::from_ptr(chosen).to_string_lossy().trim().to_owned();
                    if s.is_empty() {
                        "Qualcomm Hexagon NPU".to_owned()
                    } else {
                        s
                    }
                }
            };
            seen.push(format!("{label} (type {kind})"));
            if kind == wanted_type {
                return Ok((ep_dev, label));
            }
        }

        Err(format!("{NO_USABLE_DEVICE} (QNN devices found: {seen:?})"))
    }

    fn create_session_options(&self) -> Result<OrtSessionOptionsHandle, String> {
        let mut opts = ptr::null_mut();
        // SAFETY: `opts` receives the new session options handle.
        let status = unsafe {
            let f: unsafe extern "system" fn(*mut *mut OrtSessionOptions) -> *mut OrtStatus =
                self.fn_at(slot::CREATE_SESSION_OPTIONS);
            f(&mut opts)
        };
        self.check(status)?;
        Ok(OrtSessionOptionsHandle {
            raw: opts,
            api: *self,
        })
    }

    fn add_session_config(
        &self,
        opts: &OrtSessionOptionsHandle,
        key: &CStr,
        value: &CStr,
    ) -> Result<(), String> {
        // SAFETY: `opts.raw`, `key`, and `value` are valid for the call.
        let status = unsafe {
            let f: unsafe extern "system" fn(
                *mut OrtSessionOptions,
                *const c_char,
                *const c_char,
            ) -> *mut OrtStatus = self.fn_at(slot::ADD_SESSION_CONFIG_ENTRY);
            f(opts.raw, key.as_ptr(), value.as_ptr())
        };
        self.check(status)
    }

    fn append_ep_v2(
        &self,
        opts: &OrtSessionOptionsHandle,
        env: &OrtEnvHandle,
        ep_device: *const OrtEpDevice,
        options: &[(&CStr, &CStr)],
    ) -> Result<(), String> {
        let devices = [ep_device];
        let keys: Vec<*const c_char> = options.iter().map(|(k, _)| k.as_ptr()).collect();
        let vals: Vec<*const c_char> = options.iter().map(|(_, v)| v.as_ptr()).collect();
        // SAFETY: all pointers and lengths match for the duration of the call.
        let status = unsafe {
            let f: unsafe extern "system" fn(
                *mut OrtSessionOptions,
                *mut OrtEnv,
                *const *const OrtEpDevice,
                usize,
                *const *const c_char,
                *const *const c_char,
                usize,
            ) -> *mut OrtStatus = self.fn_at(slot::SESSION_OPTIONS_APPEND_EXECUTION_PROVIDER_V2);
            f(
                opts.raw,
                env.raw,
                devices.as_ptr(),
                devices.len(),
                keys.as_ptr(),
                vals.as_ptr(),
                options.len(),
            )
        };
        self.check(status)
    }

    fn create_session(
        &self,
        env: &OrtEnvHandle,
        model_path: &Path,
        opts: &OrtSessionOptionsHandle,
    ) -> Result<OrtSessionHandle, String> {
        let wide = OrtPath::new(model_path)?;
        let mut session = ptr::null_mut();
        // SAFETY: `env.raw`, `wide`, and `opts.raw` are valid; `session` receives the handle.
        let status = unsafe {
            let f: unsafe extern "system" fn(
                *const OrtEnv,
                *const OrtChar,
                *const OrtSessionOptions,
                *mut *mut OrtSession,
            ) -> *mut OrtStatus = self.fn_at(slot::CREATE_SESSION);
            f(env.raw, wide.as_ptr(), opts.raw, &mut session)
        };
        self.check(status)?;
        Ok(OrtSessionHandle {
            raw: session,
            api: *self,
        })
    }

    fn default_allocator(&self) -> Result<*mut OrtAllocator, String> {
        let mut alloc = ptr::null_mut();
        // SAFETY: returns ORT's process-lifetime default CPU allocator.
        let status = unsafe {
            let f: unsafe extern "system" fn(*mut *mut OrtAllocator) -> *mut OrtStatus =
                self.fn_at(slot::GET_ALLOCATOR_WITH_DEFAULT_OPTIONS);
            f(&mut alloc)
        };
        self.check(status)?;
        Ok(alloc)
    }

    fn create_cpu_memory_info(&self) -> Result<OrtMemoryInfoHandle, String> {
        let mut info = ptr::null_mut();
        // SAFETY: creates an `OrtMemoryInfo` for host CPU buffers.
        let status = unsafe {
            let f: unsafe extern "system" fn(
                c_int,
                c_int,
                *mut *mut OrtMemoryInfo,
            ) -> *mut OrtStatus = self.fn_at(slot::CREATE_CPU_MEMORY_INFO);
            f(ORT_ARENA_ALLOCATOR, ORT_MEM_TYPE_DEFAULT, &mut info)
        };
        self.check(status)?;
        Ok(OrtMemoryInfoHandle {
            raw: info,
            api: *self,
        })
    }

    fn session_output_names(
        &self,
        session: &OrtSessionHandle,
        alloc: *mut OrtAllocator,
    ) -> Result<Vec<CString>, String> {
        let mut count = 0;
        // SAFETY: `session.raw` is valid.
        let status = unsafe {
            let f: unsafe extern "system" fn(*const OrtSession, *mut usize) -> *mut OrtStatus =
                self.fn_at(slot::SESSION_GET_OUTPUT_COUNT);
            f(session.raw, &mut count)
        };
        self.check(status)?;
        let get_name: unsafe extern "system" fn(
            *const OrtSession,
            usize,
            *mut OrtAllocator,
            *mut *mut c_char,
        ) -> *mut OrtStatus =
            // SAFETY: verified slot signature.
            unsafe { self.fn_at(slot::SESSION_GET_OUTPUT_NAME) };
        let free_fn: unsafe extern "system" fn(*mut OrtAllocator, *mut c_void) -> *mut OrtStatus =
            // SAFETY: verified slot signature.
            unsafe { self.fn_at(slot::ALLOCATOR_FREE) };

        let mut names = Vec::with_capacity(count);
        for i in 0..count {
            let mut raw = ptr::null_mut();
            // SAFETY: `session.raw` and `alloc` are valid; `raw` is freed via `AllocatorFree`.
            let status = unsafe { get_name(session.raw, i, alloc, &mut raw) };
            self.check(status)?;
            // SAFETY: `raw` is a NUL-terminated string allocated by `alloc`.
            let name = unsafe { CStr::from_ptr(raw).to_owned() };
            // SAFETY: freeing `raw` with the allocator that allocated it.
            let _ = self.check(unsafe { free_fn(alloc, raw.cast()) });
            names.push(name);
        }
        Ok(names)
    }

    fn session_inputs_with_shapes(
        &self,
        session: &OrtSessionHandle,
        alloc: *mut OrtAllocator,
    ) -> Result<Vec<(CString, Vec<i64>)>, String> {
        let mut count = 0;
        // SAFETY: `session.raw` is valid.
        let status = unsafe {
            let f: unsafe extern "system" fn(*const OrtSession, *mut usize) -> *mut OrtStatus =
                self.fn_at(slot::SESSION_GET_INPUT_COUNT);
            f(session.raw, &mut count)
        };
        self.check(status)?;
        let get_name: unsafe extern "system" fn(
            *const OrtSession,
            usize,
            *mut OrtAllocator,
            *mut *mut c_char,
        ) -> *mut OrtStatus =
            // SAFETY: verified slot signature.
            unsafe { self.fn_at(slot::SESSION_GET_INPUT_NAME) };
        let free_fn: unsafe extern "system" fn(*mut OrtAllocator, *mut c_void) -> *mut OrtStatus =
            // SAFETY: verified slot signature.
            unsafe { self.fn_at(slot::ALLOCATOR_FREE) };
        let get_type_info: unsafe extern "system" fn(
            *const OrtSession,
            usize,
            *mut *mut OrtTypeInfo,
        ) -> *mut OrtStatus =
            // SAFETY: verified slot signature.
            unsafe { self.fn_at(slot::SESSION_GET_INPUT_TYPE_INFO) };
        let cast_tensor: unsafe extern "system" fn(
            *const OrtTypeInfo,
            *mut *const OrtTensorTypeAndShapeInfo,
        ) -> *mut OrtStatus =
            // SAFETY: verified slot signature.
            unsafe { self.fn_at(slot::CAST_TYPE_INFO_TO_TENSOR_INFO) };
        let get_dims_count: unsafe extern "system" fn(
            *const OrtTensorTypeAndShapeInfo,
            *mut usize,
        ) -> *mut OrtStatus =
            // SAFETY: verified slot signature.
            unsafe { self.fn_at(slot::GET_DIMENSIONS_COUNT) };
        let get_dims: unsafe extern "system" fn(
            *const OrtTensorTypeAndShapeInfo,
            *mut i64,
            usize,
        ) -> *mut OrtStatus =
            // SAFETY: verified slot signature.
            unsafe { self.fn_at(slot::GET_DIMENSIONS) };

        let mut inputs = Vec::with_capacity(count);
        for i in 0..count {
            let mut raw = ptr::null_mut();
            // SAFETY: `session.raw` and `alloc` are valid.
            let status = unsafe { get_name(session.raw, i, alloc, &mut raw) };
            self.check(status)?;
            // SAFETY: `raw` is a NUL-terminated string allocated by `alloc`.
            let name = unsafe { CStr::from_ptr(raw).to_owned() };
            // SAFETY: freeing `raw` with `alloc`.
            let _ = self.check(unsafe { free_fn(alloc, raw.cast()) });

            let mut type_info = ptr::null_mut();
            // SAFETY: `session.raw` is valid.
            let status = unsafe { get_type_info(session.raw, i, &mut type_info) };
            self.check(status)?;
            let type_info = OrtTypeInfoHandle {
                raw: type_info,
                api: *self,
            };
            let mut tensor_info = ptr::null();
            // SAFETY: `tensor_info` is borrowed from `type_info` and must not be released.
            let status = unsafe { cast_tensor(type_info.raw, &mut tensor_info) };
            self.check(status)?;
            if tensor_info.is_null() {
                return Err(format!("Model input {:?} is not a tensor", name));
            }
            let mut ndims = 0;
            // SAFETY: `tensor_info` is non-null.
            let status = unsafe { get_dims_count(tensor_info, &mut ndims) };
            self.check(status)?;
            let mut dims = vec![0_i64; ndims];
            // SAFETY: `dims` has room for `ndims` elements.
            let status = unsafe { get_dims(tensor_info, dims.as_mut_ptr(), ndims) };
            self.check(status)?;
            inputs.push((name, dims));
        }
        Ok(inputs)
    }

    /// Create an `OrtValue` viewing caller-owned buffer `data`.
    ///
    /// # Safety
    /// The returned handle must be dropped before `data` is dropped or mutated.
    unsafe fn tensor_view<T>(
        &self,
        mem: &OrtMemoryInfoHandle,
        data: &[T],
        shape: &[i64],
        elem_type: c_int,
    ) -> Result<OrtValueHandle, String> {
        let mut value = ptr::null_mut();
        let byte_len = std::mem::size_of_val(data);
        // SAFETY: caller guarantees `data` outlives the returned `OrtValueHandle` and ORT
        // only reads input tensors passed to `Run`.
        let status = unsafe {
            let f: unsafe extern "system" fn(
                *const OrtMemoryInfo,
                *mut c_void,
                usize,
                *const i64,
                usize,
                c_int,
                *mut *mut OrtValue,
            ) -> *mut OrtStatus = self.fn_at(slot::CREATE_TENSOR_WITH_DATA_AS_ORT_VALUE);
            f(
                mem.raw,
                data.as_ptr().cast_mut().cast(),
                byte_len,
                shape.as_ptr(),
                shape.len(),
                elem_type,
                &mut value,
            )
        };
        self.check(status)?;
        Ok(OrtValueHandle {
            raw: value,
            api: *self,
        })
    }

    fn run(
        &self,
        session: &OrtSessionHandle,
        input_names: &[*const c_char],
        inputs: &[*const OrtValue],
        output_names: &[*const c_char],
    ) -> Result<Vec<OrtValueHandle>, String> {
        let mut raw_outputs: Vec<*mut OrtValue> = vec![ptr::null_mut(); output_names.len()];
        // SAFETY: `input_names` and `inputs` have equal lengths, `output_names` and `raw_outputs`
        // have equal lengths, and every pointer is valid for the duration of `Run`.
        let status = unsafe {
            let f: unsafe extern "system" fn(
                *mut OrtSession,
                *const OrtRunOptions,
                *const *const c_char,
                *const *const OrtValue,
                usize,
                *const *const c_char,
                usize,
                *mut *mut OrtValue,
            ) -> *mut OrtStatus = self.fn_at(slot::RUN);
            f(
                session.raw,
                ptr::null(),
                input_names.as_ptr(),
                inputs.as_ptr(),
                inputs.len(),
                output_names.as_ptr(),
                output_names.len(),
                raw_outputs.as_mut_ptr(),
            )
        };
        if let Err(err) = self.check(status) {
            // Release any partially populated outputs before returning the error.
            for raw in raw_outputs {
                if !raw.is_null() {
                    drop(OrtValueHandle { raw, api: *self });
                }
            }
            return Err(err);
        }
        Ok(raw_outputs
            .into_iter()
            .map(|raw| OrtValueHandle { raw, api: *self })
            .collect())
    }

    fn read_logits(&self, value: &OrtValueHandle, dst: &mut Vec<f32>) -> Result<(), String> {
        let mut shape_info = ptr::null_mut();
        // SAFETY: `value.raw` is a live tensor `OrtValue`.
        let status = unsafe {
            let f: unsafe extern "system" fn(
                *const OrtValue,
                *mut *mut OrtTensorTypeAndShapeInfo,
            ) -> *mut OrtStatus = self.fn_at(slot::GET_TENSOR_TYPE_AND_SHAPE);
            f(value.raw, &mut shape_info)
        };
        self.check(status)?;
        let shape_info = OrtTensorShapeInfoHandle {
            raw: shape_info,
            api: *self,
        };

        let mut elem_type: c_int = 0;
        // SAFETY: `shape_info.raw` is valid.
        let status = unsafe {
            let f: unsafe extern "system" fn(
                *const OrtTensorTypeAndShapeInfo,
                *mut c_int,
            ) -> *mut OrtStatus = self.fn_at(slot::GET_TENSOR_ELEMENT_TYPE);
            f(shape_info.raw, &mut elem_type)
        };
        self.check(status)?;

        let mut count: usize = 0;
        // SAFETY: `shape_info.raw` is valid.
        let status = unsafe {
            let f: unsafe extern "system" fn(
                *const OrtTensorTypeAndShapeInfo,
                *mut usize,
            ) -> *mut OrtStatus = self.fn_at(slot::GET_TENSOR_SHAPE_ELEMENT_COUNT);
            f(shape_info.raw, &mut count)
        };
        self.check(status)?;
        if count < VOCAB_SIZE {
            return Err(format!(
                "Unexpected logits size {count} (expected at least {VOCAB_SIZE})"
            ));
        }

        let mut data_ptr: *mut c_void = ptr::null_mut();
        // SAFETY: `value.raw` is a live tensor `OrtValue`.
        let status = unsafe {
            let f: unsafe extern "system" fn(*mut OrtValue, *mut *mut c_void) -> *mut OrtStatus =
                self.fn_at(slot::GET_TENSOR_MUTABLE_DATA);
            f(value.raw, &mut data_ptr)
        };
        self.check(status)?;
        if data_ptr.is_null() {
            return Err("Decoder returned null logits tensor".into());
        }

        dst.clear();
        dst.reserve(count);
        match elem_type {
            ONNX_TENSOR_ELEMENT_DATA_TYPE_FLOAT16 => {
                // SAFETY: ORT reports `count` `FLOAT16` elements backed by `value.raw`.
                let slice = unsafe { std::slice::from_raw_parts(data_ptr.cast::<u16>(), count) };
                dst.extend(slice.iter().copied().map(f16::to_f32));
            }
            ONNX_TENSOR_ELEMENT_DATA_TYPE_FLOAT => {
                // SAFETY: ORT reports `count` `FLOAT` elements backed by `value.raw`.
                let slice = unsafe { std::slice::from_raw_parts(data_ptr.cast::<f32>(), count) };
                dst.extend_from_slice(slice);
            }
            other => {
                return Err(format!("Unsupported logits element type {other}"));
            }
        }
        Ok(())
    }
}

struct OrtEnvHandle {
    raw: *mut OrtEnv,
    api: Api,
}
impl Drop for OrtEnvHandle {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            // SAFETY: releasing a live `OrtEnv` once.
            unsafe {
                let f: unsafe extern "system" fn(*mut OrtEnv) = self.api.fn_at(slot::RELEASE_ENV);
                f(self.raw);
            }
        }
    }
}

struct OrtSessionOptionsHandle {
    raw: *mut OrtSessionOptions,
    api: Api,
}
impl Drop for OrtSessionOptionsHandle {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            // SAFETY: releasing a live `OrtSessionOptions` once.
            unsafe {
                let f: unsafe extern "system" fn(*mut OrtSessionOptions) =
                    self.api.fn_at(slot::RELEASE_SESSION_OPTIONS);
                f(self.raw);
            }
        }
    }
}

struct OrtSessionHandle {
    raw: *mut OrtSession,
    api: Api,
}
impl Drop for OrtSessionHandle {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            // SAFETY: releasing a live `OrtSession` once.
            unsafe {
                let f: unsafe extern "system" fn(*mut OrtSession) =
                    self.api.fn_at(slot::RELEASE_SESSION);
                f(self.raw);
            }
        }
    }
}

struct OrtMemoryInfoHandle {
    raw: *mut OrtMemoryInfo,
    api: Api,
}
impl Drop for OrtMemoryInfoHandle {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            // SAFETY: releasing a live `OrtMemoryInfo` once.
            unsafe {
                let f: unsafe extern "system" fn(*mut OrtMemoryInfo) =
                    self.api.fn_at(slot::RELEASE_MEMORY_INFO);
                f(self.raw);
            }
        }
    }
}

struct OrtValueHandle {
    raw: *mut OrtValue,
    api: Api,
}
impl Drop for OrtValueHandle {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            // SAFETY: releasing a live `OrtValue` once.
            unsafe {
                let f: unsafe extern "system" fn(*mut OrtValue) =
                    self.api.fn_at(slot::RELEASE_VALUE);
                f(self.raw);
            }
        }
    }
}

struct OrtTypeInfoHandle {
    raw: *mut OrtTypeInfo,
    api: Api,
}
impl Drop for OrtTypeInfoHandle {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            // SAFETY: releasing a live `OrtTypeInfo` once.
            unsafe {
                let f: unsafe extern "system" fn(*mut OrtTypeInfo) =
                    self.api.fn_at(slot::RELEASE_TYPE_INFO);
                f(self.raw);
            }
        }
    }
}

struct OrtTensorShapeInfoHandle {
    raw: *mut OrtTensorTypeAndShapeInfo,
    api: Api,
}
impl Drop for OrtTensorShapeInfoHandle {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            // SAFETY: releasing a live `OrtTensorTypeAndShapeInfo` once.
            unsafe {
                let f: unsafe extern "system" fn(*mut OrtTensorTypeAndShapeInfo) =
                    self.api.fn_at(slot::RELEASE_TENSOR_TYPE_AND_SHAPE_INFO);
                f(self.raw);
            }
        }
    }
}

/// Zero-initialised self-attention KV cache input for step 0.
/// `value` is declared before `_backing` so the ORT tensor view is released before the buffer.
struct ZeroCache {
    name: CString,
    value: OrtValueHandle,
    _backing: Vec<u16>,
}

struct Runtime {
    api: Api,
    env: OrtEnvHandle,
    ep_device: *const OrtEpDevice,
    device_name: String,
    _library: Library,
}

/// Locate the ONNX Runtime and QNN execution provider DLLs.
fn locate_runtime() -> Result<(PathBuf, PathBuf), String> {
    let mut dirs = Vec::new();
    if let Some(dir) = std::env::var_os("WHISPER_NPU_RUNTIME_DIR") {
        dirs.push(PathBuf::from(dir));
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        dirs.push(parent.join("npu-runtime"));
        dirs.push(parent.to_path_buf());
    }

    let ort_name = dll_name("onnxruntime");
    let qnn_name = dll_name("onnxruntime_providers_qnn");

    let ort_path = dirs
        .iter()
        .map(|d| d.join(&ort_name))
        .find(|p| p.is_file())
        .ok_or_else(|| format!("{NO_USABLE_DEVICE} ({ort_name} not found)"))?;

    let qnn_path = std::env::var_os("WHISPER_NPU_QNN_DLL")
        .map(PathBuf::from)
        .filter(|p| p.is_file())
        .or_else(|| dirs.iter().map(|d| d.join(&qnn_name)).find(|p| p.is_file()))
        .ok_or_else(|| format!("{NO_USABLE_DEVICE} ({qnn_name} not found)"))?;

    Ok((ort_path, qnn_path))
}

fn dll_name(stem: &str) -> String {
    format!(
        "{}{stem}{}",
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_SUFFIX
    )
}

#[cfg(windows)]
fn add_dll_search_dir(dir: &Path) {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::LibraryLoader::SetDllDirectoryW;
    let wide: Vec<u16> = dir
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: `wide` is a valid NUL-terminated UTF-16 path.
    unsafe {
        SetDllDirectoryW(wide.as_ptr());
    }
}

#[cfg(not(windows))]
fn add_dll_search_dir(_dir: &Path) {}

impl Runtime {
    fn open(allow_software: bool) -> Result<Self, String> {
        let (ort_path, qnn_path) = locate_runtime()?;
        if let Some(qnn_dir) = qnn_path.parent() {
            add_dll_search_dir(qnn_dir);
        } else if let Some(ort_dir) = ort_path.parent() {
            add_dll_search_dir(ort_dir);
        }

        // SAFETY: loading the bundled/staged ONNX Runtime shared library.
        let library = unsafe { Library::new(&ort_path) }.map_err(|e| {
            format!(
                "{NO_USABLE_DEVICE} (could not load {}: {e})",
                ort_path.display()
            )
        })?;

        // SAFETY: `OrtGetApiBase` is ONNX Runtime's stable C entrypoint.
        let get_base: libloading::Symbol<'_, unsafe extern "system" fn() -> *const OrtApiBase> =
            unsafe { library.get(b"OrtGetApiBase\0") }
                .map_err(|e| format!("Invalid ONNX Runtime library (OrtGetApiBase): {e}"))?;
        // SAFETY: calling `OrtGetApiBase()` returns a pointer to static `OrtApiBase`.
        let base = unsafe { get_base() };
        if base.is_null() {
            return Err("OrtGetApiBase returned null".into());
        }
        // SAFETY: `base` is non-null; request API version >= 22 (v1.22+).
        let vtable = unsafe { ((*base).get_api)(ORT_API_VERSION) };
        if vtable.is_null() {
            // SAFETY: read version string for diagnostics.
            let ver = unsafe {
                let p = ((*base).get_version_string)();
                if p.is_null() {
                    "unknown".into()
                } else {
                    CStr::from_ptr(p).to_string_lossy().into_owned()
                }
            };
            return Err(format!(
                "{NO_USABLE_DEVICE} (ONNX Runtime {ver} does not support C API v{ORT_API_VERSION})"
            ));
        }

        let api = Api { vtable };
        let env = api.create_env()?;
        let ep_name = CString::new(QNN_EP_NAME).map_err(|e| e.to_string())?;
        api.register_ep_library(&env, &ep_name, &qnn_path)
            .map_err(|e| format!("{NO_USABLE_DEVICE} (QNN provider failed to load: {e})"))?;
        let (ep_device, device_name) = api.find_qnn_device(&env, allow_software)?;

        Ok(Self {
            api,
            env,
            ep_device,
            device_name,
            _library: library,
        })
    }
}

/// Probe whether ONNX Runtime + QNN find a usable Hexagon NPU on this computer, returning its
/// device name (without loading a model).
pub fn probe(allow_software: bool) -> Result<String, String> {
    let runtime = Runtime::open(allow_software)?;
    Ok(runtime.device_name)
}

/// Loaded Qualcomm precompiled Whisper encoder + decoder running on the Hexagon NPU.
///
/// Field declaration order matches strict reverse drop order: tensor values -> sessions ->
/// session options -> memory info -> env -> shared library.
pub struct NpuSession {
    sound: Vec<(CString, OrtValueHandle)>,
    past: Vec<(CString, OrtValueHandle)>,
    no_past: Vec<ZeroCache>,
    encoder_output_names: Vec<CString>,
    decoder_output_names: Vec<CString>,
    /// Output index of `logits` in `decoder_output_names`.
    logits_index: usize,
    /// For each decoder output index != `logits_index`, the corresponding `*_in` input name.
    decoder_out_to_in: Vec<Option<CString>>,
    mask: Vec<u16>,
    logits: Vec<f32>,
    device_name: String,
    decoder: OrtSessionHandle,
    encoder: OrtSessionHandle,
    _session_options: OrtSessionOptionsHandle,
    memory_info: OrtMemoryInfoHandle,
    _env: OrtEnvHandle,
    api: Api,
    _library: Library,
}

impl NpuSession {
    /// Open the NPU runtime, verify a Hexagon NPU is present, and load `encoder.onnx` and
    /// `decoder.onnx` from `model_dir` (after `verify` has already checked the model files).
    pub fn load(
        model_dir: &Path,
        allow_software: bool,
        verify: impl FnOnce() -> Result<(), String>,
    ) -> Result<Self, String> {
        // Discover the NPU first so a computer without one fails quickly without hashing models.
        let runtime = Runtime::open(allow_software)?;
        verify()?;

        let api = runtime.api;
        let opts = api.create_session_options()?;
        api.add_session_config(&opts, c"session.disable_cpu_ep_fallback", c"1")?;
        let perf_mode = std::env::var("WHISPER_NPU_PERF_MODE").ok();
        let perf_cstr = CString::new(perf_mode.as_deref().unwrap_or("sustained_high_performance"))
            .unwrap_or_else(|_| c"sustained_high_performance".to_owned());
        api.append_ep_v2(
            &opts,
            &runtime.env,
            runtime.ep_device,
            &[
                (c"backend_type", c"htp"),
                (c"htp_performance_mode", &perf_cstr),
            ],
        )?;

        // ONNX Runtime's QNN EpContext loader narrows the model path when opening external
        // `.bin` weights, corrupting non-ASCII characters even under a UTF-8 code page. Setting
        // the working directory via Unicode-aware `set_current_dir` and opening pure-ASCII
        // relative filenames (`encoder.onnx`, `decoder.onnx`) works for any Windows username,
        // and `DirGuard` restores the directory immediately so the model folder is never locked.
        let _cwd = DirGuard::enter(model_dir)?;
        let encoder = api
            .create_session(&runtime.env, Path::new("encoder.onnx"), &opts)
            .map_err(|e| format!("Could not load NPU encoder: {e}"))?;
        let decoder = api
            .create_session(&runtime.env, Path::new("decoder.onnx"), &opts)
            .map_err(|e| format!("Could not load NPU decoder: {e}"))?;
        drop(_cwd);

        let alloc = api.default_allocator()?;
        let memory_info = api.create_cpu_memory_info()?;
        let encoder_output_names = api.session_output_names(&encoder, alloc)?;
        let decoder_output_names = api.session_output_names(&decoder, alloc)?;
        let decoder_inputs = api.session_inputs_with_shapes(&decoder, alloc)?;

        let logits_index = decoder_output_names
            .iter()
            .position(|name| name.as_bytes() == b"logits")
            .ok_or_else(|| "NPU decoder has no 'logits' output".to_owned())?;

        let mut decoder_out_to_in = Vec::with_capacity(decoder_output_names.len());
        for (idx, name) in decoder_output_names.iter().enumerate() {
            if idx == logits_index {
                decoder_out_to_in.push(None);
            } else {
                let s = name.to_string_lossy();
                let mapped = s.replace("_out", "_in");
                let cstr = CString::new(mapped).map_err(|e| e.to_string())?;
                decoder_out_to_in.push(Some(cstr));
            }
        }

        let mut no_past = Vec::new();
        for (name, dims) in decoder_inputs {
            if !name.to_string_lossy().contains("_cache_self_") {
                continue;
            }
            let elems: usize = dims.iter().try_fold(1_usize, |acc, &d| {
                let dim =
                    usize::try_from(d).map_err(|_| format!("Invalid KV cache dimension {d}"))?;
                acc.checked_mul(dim)
                    .ok_or_else(|| "KV cache shape overflow".to_owned())
            })?;
            let backing = vec![0_u16; elems];
            // SAFETY: `ZeroCache` declares `value` before `_backing`, and `_backing` is never
            // mutated or reallocated after creation.
            let value = unsafe {
                api.tensor_view(
                    &memory_info,
                    &backing,
                    &dims,
                    ONNX_TENSOR_ELEMENT_DATA_TYPE_FLOAT16,
                )?
            };
            no_past.push(ZeroCache {
                name,
                value,
                _backing: backing,
            });
        }

        let neg_100 = f16::from_f32(-100.0);
        Ok(Self {
            sound: Vec::new(),
            past: Vec::new(),
            no_past,
            encoder_output_names,
            decoder_output_names,
            logits_index,
            decoder_out_to_in,
            mask: vec![neg_100; CONTEXT],
            logits: Vec::with_capacity(VOCAB_SIZE),
            device_name: runtime.device_name,
            decoder,
            encoder,
            _session_options: opts,
            memory_info,
            _env: runtime.env,
            api,
            _library: runtime._library,
        })
    }

    pub fn device(&self) -> &str {
        &self.device_name
    }
}

impl StepEngine for NpuSession {
    fn encode(&mut self, mel_f16: &[u16]) -> Result<(), String> {
        let expected = N_MELS * N_FRAMES;
        if mel_f16.len() != expected {
            return Err(format!(
                "Expected {expected} mel elements, got {}",
                mel_f16.len()
            ));
        }
        let shape = [
            1_i64,
            i64::try_from(N_MELS).map_err(|e| e.to_string())?,
            i64::try_from(N_FRAMES).map_err(|e| e.to_string())?,
        ];
        // SAFETY: `mel_f16` stays borrowed and untouched until `input` is dropped at scope end.
        let input = unsafe {
            self.api.tensor_view(
                &self.memory_info,
                mel_f16,
                &shape,
                ONNX_TENSOR_ELEMENT_DATA_TYPE_FLOAT16,
            )?
        };
        let input_names = [c"input_features".as_ptr()];
        let inputs = [input.raw.cast_const()];
        let output_names: Vec<*const c_char> = self
            .encoder_output_names
            .iter()
            .map(|n| n.as_ptr())
            .collect();

        // Release previous window's tensors first.
        self.sound.clear();
        self.past.clear();

        let outputs = self
            .api
            .run(&self.encoder, &input_names, &inputs, &output_names)
            .map_err(|e| format!("NPU encoder failed: {e}"))?;

        self.sound = self
            .encoder_output_names
            .iter()
            .cloned()
            .zip(outputs)
            .collect();
        self.mask.fill(f16::from_f32(-100.0));
        Ok(())
    }

    fn step(&mut self, token: i32, position: usize) -> Result<&[f32], String> {
        if position >= CONTEXT {
            return Err(format!("Decoder position {position} exceeds {CONTEXT}"));
        }
        self.mask[CONTEXT - 1 - position] = 0; // f16 +0.0 is 0x0000

        let token_buf = [token];
        let pos_i32 = i32::try_from(position).map_err(|e| e.to_string())?;
        let pos_buf = [pos_i32];
        let mask_shape = [
            1_i64,
            1,
            1,
            i64::try_from(CONTEXT).map_err(|e| e.to_string())?,
        ];

        // SAFETY: `token_buf`, `pos_buf`, and `self.mask` outlive these handles inside `step`.
        let token_val = unsafe {
            self.api.tensor_view(
                &self.memory_info,
                &token_buf,
                &[1, 1],
                ONNX_TENSOR_ELEMENT_DATA_TYPE_INT32,
            )?
        };
        let pos_val = unsafe {
            self.api.tensor_view(
                &self.memory_info,
                &pos_buf,
                &[1],
                ONNX_TENSOR_ELEMENT_DATA_TYPE_INT32,
            )?
        };
        let mask_val = unsafe {
            self.api.tensor_view(
                &self.memory_info,
                &self.mask,
                &mask_shape,
                ONNX_TENSOR_ELEMENT_DATA_TYPE_FLOAT16,
            )?
        };

        let past_len = if self.past.is_empty() {
            self.no_past.len()
        } else {
            self.past.len()
        };
        let total_inputs = 3 + past_len + self.sound.len();
        let mut input_names = Vec::with_capacity(total_inputs);
        let mut inputs = Vec::with_capacity(total_inputs);

        input_names.push(c"input_ids".as_ptr());
        inputs.push(token_val.raw.cast_const());
        input_names.push(c"position_ids".as_ptr());
        inputs.push(pos_val.raw.cast_const());
        input_names.push(c"attention_mask".as_ptr());
        inputs.push(mask_val.raw.cast_const());

        if self.past.is_empty() {
            for cache in &self.no_past {
                input_names.push(cache.name.as_ptr());
                inputs.push(cache.value.raw.cast_const());
            }
        } else {
            for (name, val) in &self.past {
                input_names.push(name.as_ptr());
                inputs.push(val.raw.cast_const());
            }
        }
        for (name, val) in &self.sound {
            input_names.push(name.as_ptr());
            inputs.push(val.raw.cast_const());
        }

        let output_names: Vec<*const c_char> = self
            .decoder_output_names
            .iter()
            .map(|n| n.as_ptr())
            .collect();

        let outputs = self
            .api
            .run(&self.decoder, &input_names, &inputs, &output_names)
            .map_err(|e| format!("NPU decoder failed: {e}"))?;

        // Drop temporary input views before mutating `self.past`.
        drop(mask_val);
        drop(pos_val);
        drop(token_val);

        let mut next_past = Vec::with_capacity(outputs.len().saturating_sub(1));
        for (idx, val) in outputs.into_iter().enumerate() {
            if idx == self.logits_index {
                self.api.read_logits(&val, &mut self.logits)?;
            } else if let Some(in_name) = &self.decoder_out_to_in[idx] {
                next_past.push((in_name.clone(), val));
            }
        }
        self.past = next_past;
        Ok(&self.logits)
    }
}

/// Restores the process working directory when dropped so Windows never keeps a handle open
/// on the model directory after `CreateSession` finishes.
struct DirGuard(Option<PathBuf>);

impl DirGuard {
    fn enter(dir: &Path) -> Result<Self, String> {
        let prev = std::env::current_dir().ok();
        std::env::set_current_dir(dir)
            .map_err(|e| format!("Could not access NPU model directory: {e}"))?;
        Ok(Self(prev))
    }
}

impl Drop for DirGuard {
    fn drop(&mut self) {
        if let Some(prev) = &self.0 {
            let _ = std::env::set_current_dir(prev);
        }
    }
}

/// Check that the NPU runtime library files exist beside the executable or in `WHISPER_NPU_RUNTIME_DIR`.
pub fn validate_model_dir_layout(dir: &Path) -> Result<HashMap<&'static str, PathBuf>, String> {
    let mut map = HashMap::new();
    for file in crate::NPU_MODEL_FILES {
        let p = dir.join(file);
        if !p.is_file() {
            return Err(format!("Whisper NPU model file missing: {file}"));
        }
        map.insert(file, p);
    }
    Ok(map)
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::*;

    #[test]
    fn os_path_encoding_handles_unicode_and_rejects_nul() {
        let path = Path::new("C:/Users/Frédérick/whisper-models/npu-base/encoder.onnx");
        let encoded = OrtPath::new(path).unwrap();
        assert!(encoded.is_nul_terminated());
        let bad = Path::new(OsStr::new("bad\0path"));
        assert!(OrtPath::new(bad).is_err());
    }
}
