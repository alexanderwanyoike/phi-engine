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
            "name": "audio_stop",
            "rpcMethod": "audio.stop",
            "description": "Stop a sound. With fade_seconds, a sound that plays fades out and is stopping until the fade ends. A sound that did not start yet (waiting) ends at once, also with a fade. A sound starts at the next step of the game. A second stop with a fade does nothing, and a stop with no fade ends the sound at once. Gives the new audio state.",
            "inputSchema": {
                "type": "object",
                "required": ["id"],
                "properties": {
                    "id": { "type": "integer", "minimum": 0 },
                    "fade_seconds": { "type": "number" }
                }
            }
        }),
        json!({
            "name": "audio_set_sound_volume",
            "rpcMethod": "audio.set_sound_volume",
            "description": "Set the volume of a sound. seconds is the fade time (0 or not given sets it at once). A sound that stops with a fade keeps its stop fade. Gives the new audio state.",
            "inputSchema": {
                "type": "object",
                "required": ["id", "volume"],
                "properties": {
                    "id": { "type": "integer", "minimum": 0 },
                    "volume": { "type": "number" },
                    "seconds": { "type": "number" }
                }
            }
        }),
        json!({
            "name": "audio_set_volume",
            "rpcMethod": "audio.set_volume",
            "description": "Set the master volume, which scales every sound. Gives the new audio state.",
            "inputSchema": {
                "type": "object",
                "required": ["volume"],
                "properties": { "volume": { "type": "number" } }
            }
        }),
        json!({
            "name": "audio_set_bus",
            "rpcMethod": "audio.set_bus",
            "description": "Change a bus of phi.toml. volume fades to the new volume over seconds (0 or not given sets it at once). muted silences the bus and keeps its volume. A value that is not given keeps its value. Give volume, muted or both. seconds needs volume. Gives the new audio state.",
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
        json!({
            "name": "audio_stop_bus",
            "rpcMethod": "audio.stop_bus",
            "description": "Stop all sounds of a bus of phi.toml, also the sounds of scripts, as audio_stop does with fade_seconds. A sound that did not start yet ends at once. Gives the new audio state.",
            "inputSchema": {
                "type": "object",
                "required": ["bus"],
                "properties": {
                    "bus": { "type": "string" },
                    "fade_seconds": { "type": "number" }
                }
            }
        }),
    ]
}

fn sound_file_schema() -> Value {
    json!({ "type": "string", "pattern": "^assets/[^#]+\\.([wW][aA][vV]|[oO][gG][gG])$" })
}
