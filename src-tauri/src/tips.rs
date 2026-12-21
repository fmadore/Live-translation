//! Optional tip jar for the Mac App Store build (issue #203).
//!
//! The Mac App Store build hides the Buy Me a Coffee link (`support::app_store_build()`, App
//! Review Guideline 3.1.1) and instead offers three consumable in-app purchases through StoreKit
//! 2: Small, Medium and Large tip. They unlock nothing and change nothing in the app.
//!
//! On Windows, Linux and the direct macOS disk image, `list_tips` returns `available: false` and
//! `purchase_tip` refuses to run without ever touching StoreKit. On the Mac App Store build,
//! `StoreKitBridge.swift` calls StoreKit 2 directly; if the user is offline, payments are
//! restricted, or App Store Connect has not returned the products, `list_tips` returns
//! `available: false` and the interface quietly hides the section.
//!
//! Every command takes a [`TipTier`] rather than an arbitrary product identifier, so the renderer
//! can only ever ask StoreKit about the three fixed consumable products defined here.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};
use tauri::State;

use crate::errors::{AppError, id};
use crate::support::app_store_build;

/// The three consumable tip tiers, in display order (smallest to largest).
///
/// Mirrors `TIP_TIERS` in `src/lib/types.ts` (checked by `contract.test.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TipTier {
    Small,
    Medium,
    Large,
}

impl TipTier {
    /// All tiers in canonical display order.
    pub const ALL: [Self; 3] = [Self::Small, Self::Medium, Self::Large];

    /// The permanent App Store Connect consumable product identifier for this tier.
    /// App Store Connect forbids hyphens in IAP product IDs, so the app segment uses an
    /// underscore (`live_translation`) rather than the bundle ID's hyphen.
    pub const fn product_id(self) -> &'static str {
        match self {
            Self::Small => "io.github.fmadore.live_translation.tip.small",
            Self::Medium => "io.github.fmadore.live_translation.tip.medium",
            Self::Large => "io.github.fmadore.live_translation.tip.large",
        }
    }

    /// Resolve a StoreKit product identifier back to its tier, ignoring anything unknown.
    pub fn from_product_id(product_id: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|tier| tier.product_id() == product_id)
    }

    /// All configured product identifiers in canonical order.
    pub fn all_product_ids() -> [&'static str; 3] {
        Self::ALL.map(Self::product_id)
    }
}

/// One loaded consumable tip product, with the localized price formatted by StoreKit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TipProduct {
    pub tier: TipTier,
    pub product_id: String,
    pub display_price: String,
}

/// What `list_tips` returns to the interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TipCatalog {
    /// True only in the Mac App Store build when StoreKit is available and at least one tip
    /// product loaded. False everywhere else (Windows, Linux, macOS DMG, offline, or payments
    /// restricted): the UI hides the tip jar.
    pub available: bool,
    pub products: Vec<TipProduct>,
}

impl TipCatalog {
    pub fn unavailable() -> Self {
        Self {
            available: false,
            products: Vec::new(),
        }
    }
}

/// Outcome of a `purchase_tip` call. Mirrors `TIP_PURCHASE_OUTCOMES` in `src/lib/types.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TipPurchaseOutcome {
    /// The purchase completed, was verified by StoreKit 2 and finished.
    Purchased,
    /// The user dismissed the App Store sheet without buying.
    Cancelled,
    /// Waiting for approval (for example, Ask to Buy); `tip-completed` fires if approved later.
    Pending,
}

/// Raw product record returned by the StoreKit bridge before filtering and sorting.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RawStoreProduct {
    pub product_id: String,
    pub display_price: String,
}

/// Why loading products returned nothing usable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LoadFailure {
    /// StoreKit reported payments are unavailable or disabled (`AppStore.canMakePayments == false`).
    Unavailable,
    /// StoreKit threw an error (offline, sandbox error, etc.).
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Error(String),
}

type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send>>;

/// Abstraction over StoreKit 2 so the domain logic, ordering, concurrency guard and error
/// handling are tested deterministically on every operating system without a real App Store.
pub(crate) trait TipStore: Send + Sync {
    fn load_products(
        &self,
        product_ids: Vec<&'static str>,
    ) -> BoxFuture<Result<Vec<RawStoreProduct>, LoadFailure>>;

    fn purchase(&self, product_id: &'static str) -> BoxFuture<Result<TipPurchaseOutcome, String>>;
}

/// Managed state for the Mac App Store tip jar.
pub struct Tips {
    app_store: bool,
    store: Arc<dyn TipStore>,
    in_flight: Arc<AtomicBool>,
}

impl Default for Tips {
    fn default() -> Self {
        Self {
            app_store: app_store_build(),
            store: Arc::new(platform_store()),
            in_flight: Arc::new(AtomicBool::new(false)),
        }
    }
}

/// Clears `in_flight` even if a purchase future is cancelled or panics.
struct InFlightGuard(Arc<AtomicBool>);

impl Drop for InFlightGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl Tips {
    #[cfg(test)]
    fn with_store(app_store: bool, store: Arc<dyn TipStore>) -> Self {
        Self {
            app_store,
            store,
            in_flight: Arc::new(AtomicBool::new(false)),
        }
    }

    pub async fn catalog(&self) -> TipCatalog {
        if !self.app_store {
            return TipCatalog::unavailable();
        }
        let ids = TipTier::all_product_ids().to_vec();
        match self.store.load_products(ids).await {
            Ok(raw) => normalize_catalog(raw),
            Err(LoadFailure::Unavailable) => {
                tracing::info!("StoreKit payments are unavailable on this Mac; hiding tip jar");
                TipCatalog::unavailable()
            }
            Err(LoadFailure::Error(detail)) => {
                tracing::info!("Could not load StoreKit tip products; hiding tip jar: {detail}");
                TipCatalog::unavailable()
            }
        }
    }

    pub async fn purchase(&self, tier: TipTier) -> Result<TipPurchaseOutcome, AppError> {
        if !self.app_store {
            return Err(AppError::with(
                id::TIP_PURCHASE,
                "in-app tips are only offered in the Mac App Store build",
            ));
        }
        if self
            .in_flight
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return Err(AppError::with(
                id::TIP_PURCHASE,
                "another tip purchase is already in progress",
            ));
        }
        let _guard = InFlightGuard(Arc::clone(&self.in_flight));

        self.store
            .purchase(tier.product_id())
            .await
            .map_err(|detail| AppError::with(id::TIP_PURCHASE, detail))
    }
}

/// Keep only known tip products with non-empty prices, deduplicate by tier, and sort Small →
/// Medium → Large.
fn normalize_catalog(raw: Vec<RawStoreProduct>) -> TipCatalog {
    let mut products: Vec<TipProduct> = Vec::new();
    for item in raw {
        let Some(tier) = TipTier::from_product_id(&item.product_id) else {
            continue;
        };
        let price = item.display_price.trim();
        if price.is_empty() {
            continue;
        }
        if products.iter().any(|existing| existing.tier == tier) {
            continue;
        }
        products.push(TipProduct {
            tier,
            product_id: tier.product_id().to_owned(),
            display_price: price.to_owned(),
        });
    }
    products.sort_by_key(|product| product.tier);
    TipCatalog {
        available: !products.is_empty(),
        products,
    }
}

/// List available tip products from StoreKit (Mac App Store build only). Never fails to the UI:
/// returns `available: false` when offline, restricted, or not a Mac App Store build.
#[tauri::command]
pub async fn list_tips(tips: State<'_, Tips>) -> Result<TipCatalog, AppError> {
    Ok(tips.catalog().await)
}

/// Start a StoreKit consumable purchase for one of the fixed tip tiers.
#[tauri::command]
pub async fn purchase_tip(
    tier: TipTier,
    tips: State<'_, Tips>,
) -> Result<TipPurchaseOutcome, AppError> {
    tips.purchase(tier).await
}

/// Start observing StoreKit 2 `Transaction.unfinished` and `Transaction.updates` in the Mac App
/// Store build, so Ask to Buy approvals and interrupted transactions always finish and notify the
/// operator window. No-op on Windows, Linux and the direct macOS disk image.
pub fn watch(app: &tauri::AppHandle) {
    if !app_store_build() {
        return;
    }
    #[cfg(target_os = "macos")]
    storekit_impl::start_observer(app.clone());
    #[cfg(not(target_os = "macos"))]
    let _ = app;
}

#[cfg(target_os = "macos")]
fn platform_store() -> storekit_impl::StoreKit2Store {
    storekit_impl::StoreKit2Store
}

#[cfg(not(target_os = "macos"))]
fn platform_store() -> UnsupportedStore {
    UnsupportedStore
}

#[cfg(not(target_os = "macos"))]
struct UnsupportedStore;

#[cfg(not(target_os = "macos"))]
impl TipStore for UnsupportedStore {
    fn load_products(
        &self,
        _product_ids: Vec<&'static str>,
    ) -> BoxFuture<Result<Vec<RawStoreProduct>, LoadFailure>> {
        Box::pin(async { Err(LoadFailure::Unavailable) })
    }

    fn purchase(&self, _product_id: &'static str) -> BoxFuture<Result<TipPurchaseOutcome, String>> {
        Box::pin(async { Err("StoreKit is only available on macOS".to_owned()) })
    }
}

#[cfg(target_os = "macos")]
mod storekit_impl {
    use std::ffi::{CStr, CString, c_char, c_void};
    use std::sync::OnceLock;

    use tauri::{AppHandle, Emitter};
    use tokio::sync::oneshot;

    use super::{BoxFuture, LoadFailure, RawStoreProduct, TipPurchaseOutcome, TipStore, TipTier};
    use crate::types::events;

    type StoreCallback = extern "C" fn(*mut c_void, i32, *const c_char);
    type ObserverCallback = extern "C" fn(*const c_char);

    unsafe extern "C" {
        fn lt_storekit_load_products(
            ids_json: *const c_char,
            callback: StoreCallback,
            ctx: *mut c_void,
        );
        fn lt_storekit_purchase(
            product_id: *const c_char,
            callback: StoreCallback,
            ctx: *mut c_void,
        );
        fn lt_storekit_start_observer(ids_json: *const c_char, callback: ObserverCallback);
    }

    static OBSERVER_APP: OnceLock<AppHandle> = OnceLock::new();

    /// Read a nullable C string into an owned Rust `String`.
    ///
    /// # Safety
    /// When non-null, `ptr` must point to a valid NUL-terminated C string for the duration of
    /// this call.
    unsafe fn cstr_to_string(ptr: *const c_char) -> String {
        if ptr.is_null() {
            return String::new();
        }
        // SAFETY: caller guarantees `ptr` is a valid NUL-terminated C string.
        unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned()
    }

    extern "C" fn on_load_products(ctx: *mut c_void, status: i32, payload: *const c_char) {
        if ctx.is_null() {
            return;
        }
        // SAFETY: `ctx` was created with `Box::into_raw` for this exact oneshot sender, and
        // Swift invokes this completion callback exactly once.
        let tx = unsafe { Box::from_raw(ctx.cast::<oneshot::Sender<(i32, String)>>()) };
        // SAFETY: Swift passes a valid NUL-terminated string via `withCString`.
        let text = unsafe { cstr_to_string(payload) };
        let _ = tx.send((status, text));
    }

    extern "C" fn on_purchase(ctx: *mut c_void, status: i32, payload: *const c_char) {
        if ctx.is_null() {
            return;
        }
        // SAFETY: `ctx` was created with `Box::into_raw` for this exact oneshot sender, and
        // Swift invokes this completion callback exactly once.
        let tx = unsafe { Box::from_raw(ctx.cast::<oneshot::Sender<(i32, String)>>()) };
        // SAFETY: Swift passes a valid NUL-terminated string via `withCString`.
        let text = unsafe { cstr_to_string(payload) };
        let _ = tx.send((status, text));
    }

    extern "C" fn on_transaction_finished(product_id: *const c_char) {
        // SAFETY: Swift passes a valid NUL-terminated product identifier via `withCString`.
        let id = unsafe { cstr_to_string(product_id) };
        let Some(tier) = TipTier::from_product_id(&id) else {
            return;
        };
        if let Some(app) = OBSERVER_APP.get()
            && let Err(error) = app.emit(events::TIP_COMPLETED, tier)
        {
            tracing::warn!("could not emit tip-completed event: {error}");
        }
    }

    pub(super) fn start_observer(app: AppHandle) {
        let _ = OBSERVER_APP.set(app);
        let Ok(json) = serde_json::to_string(&TipTier::all_product_ids()) else {
            return;
        };
        let Ok(c_json) = CString::new(json) else {
            return;
        };
        // SAFETY: `c_json` is NUL-terminated and Swift copies it synchronously before spawning
        // its detached observer task.
        unsafe {
            lt_storekit_start_observer(c_json.as_ptr(), on_transaction_finished);
        }
    }

    pub(super) struct StoreKit2Store;

    impl TipStore for StoreKit2Store {
        fn load_products(
            &self,
            product_ids: Vec<&'static str>,
        ) -> BoxFuture<Result<Vec<RawStoreProduct>, LoadFailure>> {
            Box::pin(async move {
                let json = serde_json::to_string(&product_ids)
                    .map_err(|e| LoadFailure::Error(e.to_string()))?;
                let c_json = CString::new(json).map_err(|e| LoadFailure::Error(e.to_string()))?;
                let (tx, rx) = oneshot::channel::<(i32, String)>();
                let ctx = Box::into_raw(Box::new(tx)).cast::<c_void>();

                // SAFETY: `c_json` is NUL-terminated and read synchronously by Swift before
                // spawning its `Task`; `ctx` is reclaimed once inside `on_load_products`.
                unsafe {
                    lt_storekit_load_products(c_json.as_ptr(), on_load_products, ctx);
                }

                let (status, payload) = rx
                    .await
                    .map_err(|_| LoadFailure::Error("StoreKit callback dropped".to_owned()))?;
                match status {
                    0 => serde_json::from_str::<Vec<RawStoreProduct>>(&payload)
                        .map_err(|e| LoadFailure::Error(format!("invalid StoreKit payload: {e}"))),
                    1 => Err(LoadFailure::Unavailable),
                    _ => Err(LoadFailure::Error(payload)),
                }
            })
        }

        fn purchase(
            &self,
            product_id: &'static str,
        ) -> BoxFuture<Result<TipPurchaseOutcome, String>> {
            Box::pin(async move {
                let c_id = CString::new(product_id).map_err(|e| e.to_string())?;
                let (tx, rx) = oneshot::channel::<(i32, String)>();
                let ctx = Box::into_raw(Box::new(tx)).cast::<c_void>();

                // SAFETY: `c_id` is NUL-terminated and copied synchronously by Swift before
                // spawning its `Task`; `ctx` is reclaimed once inside `on_purchase`.
                unsafe {
                    lt_storekit_purchase(c_id.as_ptr(), on_purchase, ctx);
                }

                let (status, payload) = rx
                    .await
                    .map_err(|_| "StoreKit purchase callback dropped".to_owned())?;
                match status {
                    0 => Ok(TipPurchaseOutcome::Purchased),
                    1 => Ok(TipPurchaseOutcome::Cancelled),
                    2 => Ok(TipPurchaseOutcome::Pending),
                    _ => Err(if payload.is_empty() {
                        "StoreKit purchase failed".to_owned()
                    } else {
                        payload
                    }),
                }
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use tokio::sync::Notify;

    use super::*;

    struct FakeStore {
        load_result: Mutex<Result<Vec<RawStoreProduct>, LoadFailure>>,
        purchase_result: Mutex<Result<TipPurchaseOutcome, String>>,
        purchased_ids: Mutex<Vec<&'static str>>,
        gate: Option<Arc<Notify>>,
    }

    impl FakeStore {
        fn with_products(products: Vec<RawStoreProduct>) -> Arc<Self> {
            Arc::new(Self {
                load_result: Mutex::new(Ok(products)),
                purchase_result: Mutex::new(Ok(TipPurchaseOutcome::Purchased)),
                purchased_ids: Mutex::new(Vec::new()),
                gate: None,
            })
        }

        fn failing_load(failure: LoadFailure) -> Arc<Self> {
            Arc::new(Self {
                load_result: Mutex::new(Err(failure)),
                purchase_result: Mutex::new(Ok(TipPurchaseOutcome::Purchased)),
                purchased_ids: Mutex::new(Vec::new()),
                gate: None,
            })
        }
    }

    impl TipStore for FakeStore {
        fn load_products(
            &self,
            _product_ids: Vec<&'static str>,
        ) -> BoxFuture<Result<Vec<RawStoreProduct>, LoadFailure>> {
            let result = self.load_result.lock().unwrap().clone();
            Box::pin(async move { result })
        }

        fn purchase(
            &self,
            product_id: &'static str,
        ) -> BoxFuture<Result<TipPurchaseOutcome, String>> {
            self.purchased_ids.lock().unwrap().push(product_id);
            let result = self.purchase_result.lock().unwrap().clone();
            let gate = self.gate.clone();
            Box::pin(async move {
                if let Some(gate) = gate {
                    gate.notified().await;
                }
                result
            })
        }
    }

    #[test]
    fn product_ids_are_reverse_domain_and_round_trip() {
        assert_eq!(
            TipTier::all_product_ids(),
            [
                "io.github.fmadore.live_translation.tip.small",
                "io.github.fmadore.live_translation.tip.medium",
                "io.github.fmadore.live_translation.tip.large",
            ]
        );
        for tier in TipTier::ALL {
            assert_eq!(TipTier::from_product_id(tier.product_id()), Some(tier));
        }
        assert_eq!(TipTier::from_product_id("unknown.product"), None);
    }

    #[tokio::test]
    async fn non_app_store_build_hides_tips_and_refuses_purchases() {
        let store = FakeStore::with_products(vec![RawStoreProduct {
            product_id: TipTier::Small.product_id().to_owned(),
            display_price: "$1.99".to_owned(),
        }]);
        let tips = Tips::with_store(false, store.clone());

        assert_eq!(tips.catalog().await, TipCatalog::unavailable());
        let err = tips.purchase(TipTier::Small).await.unwrap_err();
        assert_eq!(err.id, id::TIP_PURCHASE);
        assert!(store.purchased_ids.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn catalog_sorts_filters_and_deduplicates_products() {
        let store = FakeStore::with_products(vec![
            RawStoreProduct {
                product_id: TipTier::Large.product_id().to_owned(),
                display_price: " 9,99 € ".to_owned(),
            },
            RawStoreProduct {
                product_id: "io.github.fmadore.live_translation.tip.unknown".to_owned(),
                display_price: "$99.00".to_owned(),
            },
            RawStoreProduct {
                product_id: TipTier::Small.product_id().to_owned(),
                display_price: "1,99 €".to_owned(),
            },
            RawStoreProduct {
                product_id: TipTier::Medium.product_id().to_owned(),
                display_price: "   ".to_owned(),
            },
            RawStoreProduct {
                product_id: TipTier::Small.product_id().to_owned(),
                display_price: "duplicate".to_owned(),
            },
        ]);
        let tips = Tips::with_store(true, store);

        let catalog = tips.catalog().await;
        assert!(catalog.available);
        assert_eq!(
            catalog.products,
            vec![
                TipProduct {
                    tier: TipTier::Small,
                    product_id: TipTier::Small.product_id().to_owned(),
                    display_price: "1,99 €".to_owned(),
                },
                TipProduct {
                    tier: TipTier::Large,
                    product_id: TipTier::Large.product_id().to_owned(),
                    display_price: "9,99 €".to_owned(),
                },
            ]
        );
    }

    #[tokio::test]
    async fn unavailable_or_failed_storekit_hides_catalog_silently() {
        for failure in [
            LoadFailure::Unavailable,
            LoadFailure::Error("offline".to_owned()),
        ] {
            let tips = Tips::with_store(true, FakeStore::failing_load(failure));
            assert_eq!(tips.catalog().await, TipCatalog::unavailable());
        }
        let empty = Tips::with_store(true, FakeStore::with_products(vec![]));
        assert_eq!(empty.catalog().await, TipCatalog::unavailable());
    }

    #[tokio::test]
    async fn purchase_returns_each_outcome_and_maps_errors() {
        let store = FakeStore::with_products(vec![]);
        let tips = Tips::with_store(true, store.clone());

        for (outcome, tier) in [
            (TipPurchaseOutcome::Purchased, TipTier::Small),
            (TipPurchaseOutcome::Cancelled, TipTier::Medium),
            (TipPurchaseOutcome::Pending, TipTier::Large),
        ] {
            *store.purchase_result.lock().unwrap() = Ok(outcome);
            assert_eq!(tips.purchase(tier).await.unwrap(), outcome);
        }
        assert_eq!(
            *store.purchased_ids.lock().unwrap(),
            vec![
                TipTier::Small.product_id(),
                TipTier::Medium.product_id(),
                TipTier::Large.product_id(),
            ]
        );

        *store.purchase_result.lock().unwrap() = Err("network lost".to_owned());
        let err = tips.purchase(TipTier::Small).await.unwrap_err();
        assert_eq!(err.id, id::TIP_PURCHASE);
        assert_eq!(err.detail.as_deref(), Some("network lost"));
    }

    #[tokio::test]
    async fn concurrent_purchase_is_refused_until_first_finishes() {
        let gate = Arc::new(Notify::new());
        let store = Arc::new(FakeStore {
            load_result: Mutex::new(Ok(vec![])),
            purchase_result: Mutex::new(Ok(TipPurchaseOutcome::Purchased)),
            purchased_ids: Mutex::new(Vec::new()),
            gate: Some(Arc::clone(&gate)),
        });
        let tips = Arc::new(Tips::with_store(true, store));

        let first_tips = Arc::clone(&tips);
        let first = tokio::spawn(async move { first_tips.purchase(TipTier::Small).await });
        tokio::task::yield_now().await;

        let second = tips.purchase(TipTier::Large).await.unwrap_err();
        assert_eq!(second.id, id::TIP_PURCHASE);

        gate.notify_one();
        assert_eq!(first.await.unwrap().unwrap(), TipPurchaseOutcome::Purchased);
    }
}
