//! An agent that calls the RPC tools of a game with physics.

use phi_core::App;
use phi_rpc::{RpcDispatcher, RpcErrorObject};
use serde_json::{json, Value};

use crate::{game, project};

pub struct Agent {
    pub app: App,
    rpc: RpcDispatcher,
}

impl Agent {
    pub fn new(app: App) -> Self {
        Self {
            app,
            rpc: RpcDispatcher::new(64, 64, project::folder()),
        }
    }

    /// The game loaded the scene file a moment ago, with no frame after it.
    pub fn with_scene(file: &str) -> Self {
        let mut agent = Self::new(game::game());
        agent.call("scene.load", json!({ "path": file }));
        agent
    }

    pub fn try_call(&mut self, method: &str, params: Value) -> Result<Value, RpcErrorObject> {
        self.rpc.dispatch_with_code(&mut self.app, method, params)
    }

    pub fn call(&mut self, method: &str, params: Value) -> Value {
        self.try_call(method, params).unwrap()
    }

    pub fn error(&mut self, method: &str, params: Value) -> RpcErrorObject {
        self.try_call(method, params).unwrap_err()
    }
}
