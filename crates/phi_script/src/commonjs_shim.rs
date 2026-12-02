/// Gives the CommonJS globals that a script bundle writes its exports to. A host runs it
/// before the bundle.
pub const COMMONJS_SHIM: &str =
    "globalThis.module = { exports: {} }; globalThis.exports = globalThis.module.exports;";
