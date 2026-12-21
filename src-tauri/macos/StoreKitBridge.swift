// StoreKit 2 bridge for the Mac App Store tip jar (issue #203).
//
// Compiled into a static library on macOS by `src-tauri/build.rs` and linked into the app binary.
// Every function uses a plain C ABI (`@_cdecl`) and passes UTF-8 JSON strings back through a
// completion callback, so Rust owns all memory across the boundary and no Swift type escapes.
//
// Only invoked when `support::app_store_build()` is true (the sandboxed Mac App Store build);
// the direct disk image never touches StoreKit.

import Foundation
import StoreKit

/// Completion callback for `lt_storekit_load_products` and `lt_storekit_purchase`.
///
/// Status codes:
/// - load_products: 0 = ok (payload is JSON array), 1 = payments unavailable, 2 = error
/// - purchase:      0 = purchased, 1 = userCancelled, 2 = pending (Ask to Buy), 3 = error
public typealias LTStoreCallback =
    @convention(c) (UnsafeMutableRawPointer?, Int32, UnsafePointer<CChar>?) -> Void

/// Callback invoked whenever `Transaction.unfinished` or `Transaction.updates` finishes a
/// verified tip transaction outside an active `purchase()` call (for example, Ask to Buy approved
/// later, or a transaction left unfinished by an earlier crash). Payload is the product ID.
public typealias LTObserverCallback = @convention(c) (UnsafePointer<CChar>?) -> Void

/// Boxes an opaque Rust context pointer across Swift concurrency boundaries. Ownership transfers
/// to the callback exactly once, where Rust reclaims it with `Box::from_raw`.
private struct SendableContext: @unchecked Sendable {
    let raw: UnsafeMutableRawPointer?
}

private struct LoadedProduct: Encodable {
    let productId: String
    let displayPrice: String
}

/// Caches loaded `Product` values for subsequent purchases and guarantees the background
/// transaction observer starts at most once per process.
private actor StoreCache {
    static let shared = StoreCache()

    private var products: [String: Product] = [:]
    private var observerStarted = false

    func store(_ loaded: [Product]) {
        for product in loaded {
            products[product.id] = product
        }
    }

    func product(for id: String) -> Product? {
        products[id]
    }

    func claimObserver() -> Bool {
        if observerStarted {
            return false
        }
        observerStarted = true
        return true
    }
}

private func deliver(_ callback: LTStoreCallback, _ ctx: UnsafeMutableRawPointer?, _ status: Int32, _ message: String) {
    message.withCString { ptr in
        callback(ctx, status, ptr)
    }
}

@_cdecl("lt_storekit_load_products")
public func ltStoreKitLoadProducts(
    _ idsPtr: UnsafePointer<CChar>?,
    _ callback: LTStoreCallback?,
    _ ctx: UnsafeMutableRawPointer?
) {
    guard let callback else { return }
    let idsJson = idsPtr.map { String(cString: $0) } ?? "[]"
    let box = SendableContext(raw: ctx)

    Task {
        guard AppStore.canMakePayments else {
            deliver(callback, box.raw, 1, "")
            return
        }
        guard
            let data = idsJson.data(using: .utf8),
            let ids = try? JSONDecoder().decode([String].self, from: data),
            !ids.isEmpty
        else {
            deliver(callback, box.raw, 2, "invalid product identifier list")
            return
        }

        do {
            let loaded = try await Product.products(for: ids)
            await StoreCache.shared.store(loaded)
            let items = loaded.map { LoadedProduct(productId: $0.id, displayPrice: $0.displayPrice) }
            let encoded = try JSONEncoder().encode(items)
            let json = String(data: encoded, encoding: .utf8) ?? "[]"
            deliver(callback, box.raw, 0, json)
        } catch {
            deliver(callback, box.raw, 2, error.localizedDescription)
        }
    }
}

@_cdecl("lt_storekit_purchase")
public func ltStoreKitPurchase(
    _ productIdPtr: UnsafePointer<CChar>?,
    _ callback: LTStoreCallback?,
    _ ctx: UnsafeMutableRawPointer?
) {
    guard let callback else { return }
    let productId = productIdPtr.map { String(cString: $0) } ?? ""
    let box = SendableContext(raw: ctx)

    Task {
        guard AppStore.canMakePayments else {
            deliver(callback, box.raw, 3, "In-app purchases are disabled on this Mac")
            return
        }
        guard !productId.isEmpty else {
            deliver(callback, box.raw, 3, "Missing product identifier")
            return
        }

        do {
            let product: Product
            if let cached = await StoreCache.shared.product(for: productId) {
                product = cached
            } else {
                let fetched = try await Product.products(for: [productId])
                await StoreCache.shared.store(fetched)
                guard let found = fetched.first else {
                    deliver(callback, box.raw, 3, "Product is not available in the App Store")
                    return
                }
                product = found
            }

            let result = try await product.purchase()
            switch result {
            case .success(let verification):
                switch verification {
                case .verified(let transaction):
                    await transaction.finish()
                    deliver(callback, box.raw, 0, "")
                case .unverified(_, let error):
                    deliver(callback, box.raw, 3, error.localizedDescription)
                }
            case .userCancelled:
                deliver(callback, box.raw, 1, "")
            case .pending:
                deliver(callback, box.raw, 2, "")
            @unknown default:
                deliver(callback, box.raw, 3, "Unexpected StoreKit purchase result")
            }
        } catch {
            deliver(callback, box.raw, 3, error.localizedDescription)
        }
    }
}

@_cdecl("lt_storekit_start_observer")
public func ltStoreKitStartObserver(
    _ idsPtr: UnsafePointer<CChar>?,
    _ callback: LTObserverCallback?
) {
    guard let callback else { return }
    let idsJson = idsPtr.map { String(cString: $0) } ?? "[]"
    guard
        let data = idsJson.data(using: .utf8),
        let decoded = try? JSONDecoder().decode([String].self, from: data)
    else {
        return
    }
    let allowedIds = Set(decoded)

    Task.detached(priority: .utility) {
        guard await StoreCache.shared.claimObserver() else { return }

        // Drain any consumable tip transactions left unfinished from an earlier launch first.
        for await verification in Transaction.unfinished {
            if case .verified(let transaction) = verification,
               allowedIds.contains(transaction.productID)
            {
                await transaction.finish()
                transaction.productID.withCString { ptr in
                    callback(ptr)
                }
            }
        }

        // Listen for transactions delivered out of band (for example, Ask to Buy approved later).
        for await verification in Transaction.updates {
            if case .verified(let transaction) = verification,
               allowedIds.contains(transaction.productID)
            {
                await transaction.finish()
                transaction.productID.withCString { ptr in
                    callback(ptr)
                }
            }
        }
    }
}
