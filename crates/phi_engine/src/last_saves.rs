use phi_core::World;
use phi_storage::Storage;

/// Waits until each save of the scripts is complete. The process can end after the window
/// closes, and a write that did not end is lost.
pub(crate) fn finish_last_saves(world: &mut World) {
    world.resource_or_default::<Storage>().finish();
}

#[cfg(all(test, unix))]
mod tests {
    use std::fs::{self, OpenOptions};
    use std::process::Command;
    use std::thread;
    use std::time::Duration;

    use phi_core::World;
    use phi_storage::{SaveData, SlotId, Storage, StorageTarget};

    use super::finish_last_saves;

    fn write(world: &mut World, file: &str, json: &str) {
        let id = SlotId {
            file: file.parse().unwrap(),
            slot: "main".parse().unwrap(),
        };
        let data = SaveData {
            version: 1.try_into().unwrap(),
            data: serde_json::from_str(json).unwrap(),
        };
        let storage = world.get_resource_mut::<Storage>().unwrap();
        storage.write(id, data).unwrap();
    }

    #[test]
    fn a_save_that_waits_for_a_slow_write_is_on_the_disk_at_the_end() {
        let folder = tempfile::tempdir().unwrap();
        let data = folder.path().to_path_buf();
        let saves = data.join("phi/games/Neon Survivors/saves");
        let target = StorageTarget::Folders {
            config: data.clone(),
            data,
        };
        let mut world = World::new();
        world.insert_resource(Storage::open(target, "Neon Survivors"));
        // A named pipe in the place of the first file stops the writer until the pipe closes.
        let pipe = saves.join("settings/main.json");
        fs::create_dir_all(pipe.parent().unwrap()).unwrap();
        assert!(Command::new("mkfifo")
            .arg(&pipe)
            .status()
            .unwrap()
            .success());
        write(&mut world, "settings", "[1]");
        write(&mut world, "progress", "[2]");
        let held = OpenOptions::new().write(true).open(&pipe).unwrap();
        let progress = saves.join("progress/main.json");
        assert!(!progress.exists(), "the save does not wait");
        let slow_disk = thread::spawn(move || {
            thread::sleep(Duration::from_millis(200));
            drop(held);
        });

        finish_last_saves(&mut world);

        let text = fs::read_to_string(&progress).expect("the save is on the disk");
        assert!(text.contains("[2]"), "{text}");
        slow_disk.join().unwrap();
    }
}
