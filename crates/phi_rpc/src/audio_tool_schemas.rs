use serde_json::{json, Value};

pub(crate) fn audio_tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "audio_state",
            "rpcMethod": "audio.state",
            "description": "Read the audio mix. output is device, waiting_for_press (a browser before the first press) or none (no device). volume is the master volume. Each bus of phi.toml gives name, volume, muted and fade (to and seconds_left, or null). Each sound gives id, path, bus (null for no bus), volume, output_volume (after the bus, the mute and the master volume), state (waiting, playing or stopping), loop and seconds of play.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "audio_play",
            "rpcMethod": "audio.play",
            "description": "Play a WAV or Ogg file of assets/. bus is a bus of phi.toml. With no bus, the sound uses only its volume and the master volume. volume is 1 if not given. With loop, the sound plays until a stop. fade_in_seconds fades the sound in from 0. The call waits until the file loads. Gives { id }.",
            "inputSchema": {
                "type": "object",
                "required": ["path"],
                "properties": {
                    "path": sound_file_schema(),
                    "bus": { "type": "string" },
                    "volume": { "type": "number" },
                    "loop": { "type": "boolean" },
                    "fade_in_seconds": { "type": "number" }
                }
            }
        }),
        json!({
            "name": "audio_set_bus",
            "rpcMethod": "audio.set_bus",
            "description": "Change a bus of phi.toml. volume fades to the new volume over seconds (0 or not given sets it at once). muted silences the bus and keeps its volume. A value that is not given keeps its value. Gives the new audio state.",
            "inputSchema": {
                "type": "object",
                "required": ["bus"],
                "properties": {
                    "bus": { "type": "string" },
                    "volume": { "type": "number" },
                    "muted": { "type": "boolean" },
                    "seconds": { "type": "number" }
                }
            }
        }),
    ]
}

fn sound_file_schema() -> Value {
    json!({ "type": "string", "pattern": "^assets/[^#]+\\.([wW][aA][vV]|[oO][gG][gG])$" })
}
