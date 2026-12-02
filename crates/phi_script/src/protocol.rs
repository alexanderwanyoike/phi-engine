/// The version of the step data and the commands between Rust and the runtime in the
/// `phi-engine` package. Change it together with `PROTOCOL_VERSION` in
/// `sdk/runtime/protocol.ts` when one side can no longer read the data of the other side.
pub(crate) const SCRIPT_PROTOCOL_VERSION: u32 = 1;

/// The global that the runtime sets to its script protocol version when its bundle loads.
pub(crate) const PROTOCOL_GLOBAL: &str = "__phiProtocolVersion";

/// Tells the developer which versions do not agree and how to make them agree. `found` is
/// `None` for a package that is older than the protocol version.
pub(crate) fn mismatch_message(found: Option<u32>) -> String {
    let engine = env!("CARGO_PKG_VERSION");
    let package = match found {
        Some(version) => format!("uses script protocol {version}"),
        None => "sends no script protocol version".to_owned(),
    };
    format!(
        "The phi-engine package {package}, but this phi ({engine}) uses script protocol \
         {SCRIPT_PROTOCOL_VERSION}. Run `yarn add phi-engine@{engine}` in the game folder, or \
         update phi to the version of the package. Then start the game again."
    )
}
