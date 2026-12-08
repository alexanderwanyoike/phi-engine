use std::io::Cursor;

use rodio::{decoder::DecoderError, mixer::Mixer, Decoder, Player};

use crate::{Sound, SoundFormat};

pub(crate) fn start(
    mixer: &Mixer,
    sound: &Sound,
    volume: f32,
    looped: bool,
) -> Result<Player, DecoderError> {
    let player = Player::connect_new(mixer);
    player.set_volume(volume);
    let data = Cursor::new(sound.bytes().clone());
    if looped {
        // The decoder rewinds the file bytes instead of buffering decoded samples.
        player.append(Decoder::new_looped(data)?);
    } else {
        let decoder = match sound.format() {
            SoundFormat::Wav => Decoder::new_wav(data)?,
            SoundFormat::Ogg => Decoder::new_vorbis(data)?,
        };
        player.append(decoder);
    }
    Ok(player)
}
