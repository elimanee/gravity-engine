//! The player's own sound effects for the Sonic game: WAV files kept in the
//! Sonic folder's `sounds/` (`~/.config/gravity_engine/sonic/sounds/`), put
//! there by *Sonic sounds…* (a zip or WAV files) or by hand.
//!
//! Each of the game's Sonic sounds (a [`Cue`]) plays, in this order: the
//! file chosen for it in the studio (`sounds.json` beside them), a file
//! named after it (`jump.wav`, `ring.wav`…), or the file of a Sonic 1 rip
//! named by its sound test number (`S1_A0.wav` is the jump, `S1_B5.wav` the
//! ring…). With none, the game's own synthesised sound plays (some cues
//! have none and stay silent). Nothing of these files is shipped.

use super::sfx::Sound;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A sound of the Sonic game that a file can play.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Cue {
    Jump,
    Roll,
    Rev,
    Dash,
    Skid,
    Spring,
    Ring,
    RingLoss,
    Hurt,
    Death,
    Drown,
    Badnik,
    Monitor,
    Shield,
    Checkpoint,
    Signpost,
    Tally,
    GiantRing,
    SpecialStage,
    Bumper,
    Crumble,
    WallSmash,
    Splash,
    Bubble,
    AirWarning,
    BossHit,
    Explosion,
}

impl Cue {
    pub const ALL: [Cue; 27] = [
        Cue::Jump,
        Cue::Roll,
        Cue::Rev,
        Cue::Dash,
        Cue::Skid,
        Cue::Spring,
        Cue::Ring,
        Cue::RingLoss,
        Cue::Hurt,
        Cue::Death,
        Cue::Drown,
        Cue::Badnik,
        Cue::Monitor,
        Cue::Shield,
        Cue::Checkpoint,
        Cue::Signpost,
        Cue::Tally,
        Cue::GiantRing,
        Cue::SpecialStage,
        Cue::Bumper,
        Cue::Crumble,
        Cue::WallSmash,
        Cue::Splash,
        Cue::Bubble,
        Cue::AirWarning,
        Cue::BossHit,
        Cue::Explosion,
    ];

    /// Its name in files (`jump.wav`, and in `sounds.json`).
    pub fn key(self) -> &'static str {
        match self {
            Cue::Jump => "jump",
            Cue::Roll => "roll",
            Cue::Rev => "rev",
            Cue::Dash => "dash",
            Cue::Skid => "skid",
            Cue::Spring => "spring",
            Cue::Ring => "ring",
            Cue::RingLoss => "ring_loss",
            Cue::Hurt => "hurt",
            Cue::Death => "death",
            Cue::Drown => "drown",
            Cue::Badnik => "badnik",
            Cue::Monitor => "monitor",
            Cue::Shield => "shield",
            Cue::Checkpoint => "checkpoint",
            Cue::Signpost => "signpost",
            Cue::Tally => "tally",
            Cue::GiantRing => "giant_ring",
            Cue::SpecialStage => "special_stage",
            Cue::Bumper => "bumper",
            Cue::Crumble => "crumble",
            Cue::WallSmash => "wall_smash",
            Cue::Splash => "splash",
            Cue::Bubble => "bubble",
            Cue::AirWarning => "air_warning",
            Cue::BossHit => "boss_hit",
            Cue::Explosion => "explosion",
        }
    }

    /// What it is, for the studio.
    pub fn label(self) -> &'static str {
        match self {
            Cue::Jump => "Jump",
            Cue::Roll => "Roll",
            Cue::Rev => "Spin dash rev",
            Cue::Dash => "Spin dash, dash",
            Cue::Skid => "Skid",
            Cue::Spring => "Spring",
            Cue::Ring => "Ring",
            Cue::RingLoss => "Rings lost",
            Cue::Hurt => "Hurt",
            Cue::Death => "Lost a life",
            Cue::Drown => "Drowned",
            Cue::Badnik => "Badnik destroyed",
            Cue::Monitor => "Monitor broken",
            Cue::Shield => "Shield",
            Cue::Checkpoint => "Star post",
            Cue::Signpost => "Goal signpost",
            Cue::Tally => "Tally",
            Cue::GiantRing => "Giant ring",
            Cue::SpecialStage => "Into a special stage",
            Cue::Bumper => "Bumper",
            Cue::Crumble => "Ledge crumbling",
            Cue::WallSmash => "Wall smashed",
            Cue::Splash => "Splash",
            Cue::Bubble => "Air bubble",
            Cue::AirWarning => "Air running low",
            Cue::BossHit => "Boss hit",
            Cue::Explosion => "Explosion",
        }
    }

    /// The game's own sound for it, when no file plays it (none: silent).
    pub fn fallback(self) -> Option<Sound> {
        Some(match self {
            Cue::Jump => Sound::Jump,
            Cue::Roll | Cue::Dash => Sound::Dash,
            Cue::Rev => Sound::Rev,
            Cue::Skid => Sound::Skid,
            Cue::Spring | Cue::Signpost => Sound::Spring,
            Cue::Ring => Sound::Ring,
            Cue::RingLoss => Sound::Scatter,
            Cue::Hurt | Cue::Death | Cue::Drown => Sound::Hurt,
            Cue::Badnik | Cue::Explosion => Sound::Boom,
            Cue::Monitor => Sound::Pop,
            Cue::Checkpoint => Sound::Post,
            Cue::GiantRing | Cue::SpecialStage => Sound::Warp,
            Cue::Bumper => Sound::Bumper,
            Cue::Crumble => Sound::Hit { size: 60.0, hard: 0.1 },
            Cue::WallSmash => Sound::Shatter,
            Cue::Bubble => Sound::Gulp,
            Cue::AirWarning => Sound::Chime,
            Cue::BossHit => Sound::Clang,
            Cue::Shield | Cue::Tally | Cue::Splash => return None,
        })
    }

    /// Its number in Sonic 1's sound test, which a rip's files are named
    /// by (`S1_A0.wav`); none for what Sonic 1 has no sound for.
    pub fn sonic1(self) -> Option<u8> {
        Some(match self {
            Cue::Jump => 0xA0,
            Cue::Checkpoint => 0xA1,
            Cue::Death => 0xA3,
            Cue::Skid => 0xA4,
            Cue::Hurt => 0xA6,
            Cue::Splash => 0xAA,
            Cue::BossHit => 0xAC,
            Cue::Bubble => 0xAD,
            Cue::Shield => 0xAF,
            Cue::Drown => 0xB2,
            Cue::Bumper => 0xB4,
            Cue::Ring => 0xB5,
            Cue::Crumble => 0xB9,
            Cue::Roll => 0xBE,
            Cue::Badnik | Cue::Monitor => 0xC1,
            Cue::AirWarning => 0xC2,
            Cue::GiantRing => 0xC3,
            Cue::Explosion => 0xC4,
            Cue::Tally => 0xC5,
            Cue::RingLoss => 0xC6,
            Cue::SpecialStage => 0xCA,
            Cue::WallSmash => 0xCB,
            Cue::Spring => 0xCC,
            Cue::Signpost => 0xCF,
            // Sonic 1's "teleport" dash, which Sonic 2's spin dash took.
            Cue::Dash => 0xBC,
            // Sonic 1 has no spin dash to rev.
            Cue::Rev => return None,
        })
    }

    #[cfg(test)]
    pub fn from_key(key: &str) -> Option<Cue> {
        Cue::ALL.into_iter().find(|c| c.key() == key)
    }
}

/// A sound ready to play: stereo, interleaved, at `rate` Hz.
#[derive(Clone, Debug)]
pub struct Clip {
    pub samples: Arc<Vec<f32>>,
    pub rate: u32,
}

impl Clip {
    #[cfg(test)]
    pub fn seconds(&self) -> f32 {
        self.samples.len() as f32 / 2.0 / self.rate.max(1) as f32
    }
}

/// Read a WAV file: PCM of 8, 16, 24 or 32 bits, or 32-bit float, any
/// number of channels (made stereo).
pub fn decode_wav(bytes: &[u8]) -> Result<Clip, String> {
    let u16_at = |i: usize| bytes.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let u32_at = |i: usize| bytes.get(i..i + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    if bytes.get(0..4) != Some(b"RIFF") || bytes.get(8..12) != Some(b"WAVE") {
        return Err("not a WAV file".into());
    }
    let (mut format, mut channels, mut rate, mut bits) = (None, 0u16, 0u32, 0u16);
    let mut data = None;
    let mut at = 12;
    while at + 8 <= bytes.len() {
        let id = &bytes[at..at + 4];
        let len = u32_at(at + 4).unwrap_or(0) as usize;
        let body = at + 8;
        let end = (body + len).min(bytes.len());
        match id {
            b"fmt " => {
                let mut tag = u16_at(body).unwrap_or(0);
                channels = u16_at(body + 2).unwrap_or(0);
                rate = u32_at(body + 4).unwrap_or(0);
                bits = u16_at(body + 14).unwrap_or(0);
                // WAVE_FORMAT_EXTENSIBLE: the format is in its sub-format.
                if tag == 0xFFFE {
                    tag = u16_at(body + 24).unwrap_or(0);
                }
                format = Some(tag);
            }
            b"data" => data = Some(&bytes[body..end]),
            _ => {}
        }
        // Chunks are padded to an even length.
        at = body + len + (len & 1);
    }
    let (Some(format), Some(data)) = (format, data) else { return Err("no sound in it".into()) };
    if channels == 0 || rate == 0 {
        return Err("no channels".into());
    }
    let size = (bits as usize).div_ceil(8);
    let sample = |b: &[u8]| -> f32 {
        match (format, bits) {
            (1, 8) => (b[0] as f32 - 128.0) / 128.0,
            (1, 16) => i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0,
            (1, 24) => (i32::from_le_bytes([0, b[0], b[1], b[2]]) >> 8) as f32 / 8_388_608.0,
            (1, 32) => i32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f32 / 2_147_483_648.0,
            (3, 32) => f32::from_le_bytes([b[0], b[1], b[2], b[3]]),
            _ => 0.0,
        }
    };
    if !matches!((format, bits), (1, 8 | 16 | 24 | 32) | (3, 32)) {
        return Err(format!("unsupported WAV format ({format}, {bits} bits)"));
    }
    let frame = size * channels as usize;
    let mut samples = Vec::with_capacity(data.len() / frame * 2);
    for f in data.chunks_exact(frame) {
        let left = sample(&f[..size]);
        let right = if channels > 1 { sample(&f[size..2 * size]) } else { left };
        samples.extend([left, right]);
    }
    Ok(Clip { samples: Arc::new(samples), rate })
}

/// A sound file: mono 16-bit PCM WAV of `samples` at `rate` Hz.
#[cfg(test)]
pub fn encode_wav(samples: &[f32], rate: u32) -> Vec<u8> {
    let data_len = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend(b"RIFF");
    out.extend((36 + data_len).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(rate.to_le_bytes());
    out.extend((rate * 2).to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(data_len.to_le_bytes());
    for s in samples {
        out.extend(((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    out
}

/// Where the player's sounds are kept.
pub fn folder() -> Option<PathBuf> {
    crate::config::config_dir().map(|c| c.join("sonic").join("sounds"))
}

/// Which file each cue plays, chosen in the studio (`sounds.json`): a
/// file's name, or `""` for the game's own sound. Cues not in it are found
/// by name.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Choices(pub BTreeMap<String, String>);

impl Choices {
    fn path(dir: &Path) -> PathBuf {
        dir.join("sounds.json")
    }

    pub fn read(dir: &Path) -> Choices {
        std::fs::read_to_string(Self::path(dir)).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    pub fn write(&self, dir: &Path) -> Result<(), String> {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(Self::path(dir), json).map_err(|e| e.to_string())
    }
}

/// How a cue found its file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    /// Chosen in the studio.
    Chosen,
    /// Named after the cue.
    Named,
    /// A Sonic 1 rip's, by its sound test number.
    Sonic1,
}

/// The file `cue` plays among `files` (names in the folder), and how it was
/// found; none: the game's own sound.
pub fn file_for(cue: Cue, files: &[String], choices: &Choices) -> Option<(String, Found)> {
    let stem = |f: &String| Path::new(f).file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    if let Some(chosen) = choices.0.get(cue.key()) {
        // Chosen: that file (if it is still there), or the game's own.
        return files.iter().find(|f| *f == chosen).map(|f| (f.clone(), Found::Chosen));
    }
    if let Some(f) = files.iter().find(|f| stem(f) == cue.key()) {
        return Some((f.clone(), Found::Named));
    }
    let id = cue.sonic1()?;
    let want = format!("s1_{id:02x}");
    files.iter().find(|f| stem(f) == want).map(|f| (f.clone(), Found::Sonic1))
}

/// The sound files in `dir`, by name.
pub fn files_in(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else { return vec![] };
    let mut files: Vec<String> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.to_lowercase().ends_with(".wav"))
        .collect();
    files.sort_by_key(|n| n.to_lowercase());
    files
}

/// The sounds the game plays from files.
#[derive(Clone, Debug, Default)]
pub struct SoundPack {
    pub clips: HashMap<Cue, Clip>,
    /// Each cue's file and how it was found.
    pub names: HashMap<Cue, (String, Found)>,
}

impl SoundPack {
    /// The player's (none in the web version).
    pub fn load() -> SoundPack {
        if cfg!(target_arch = "wasm32") {
            return SoundPack::default();
        }
        folder().map(|d| SoundPack::from_dir(&d)).unwrap_or_default()
    }

    pub fn from_dir(dir: &Path) -> SoundPack {
        let files = files_in(dir);
        let choices = Choices::read(dir);
        let mut pack = SoundPack::default();
        let mut decoded: HashMap<String, Option<Clip>> = HashMap::new();
        for cue in Cue::ALL {
            let Some((name, how)) = file_for(cue, &files, &choices) else { continue };
            let clip = decoded
                .entry(name.clone())
                .or_insert_with(|| std::fs::read(dir.join(&name)).ok().and_then(|b| decode_wav(&b).ok()))
                .clone();
            if let Some(clip) = clip {
                pack.clips.insert(cue, clip);
                pack.names.insert(cue, (name, how));
            }
        }
        pack
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.clips.is_empty()
    }

    /// How many cues a Sonic 1 rip plays.
    pub fn by_sonic1_number(&self) -> usize {
        self.names.values().filter(|(_, how)| *how == Found::Sonic1).count()
    }
}

/// Copy sound files into `dir`: WAV files as they are, and a zip's WAV
/// files (wherever they are in it). Returns how many were copied.
/// A file [`install`] can take sounds from (by its name).
pub fn is_sound(p: &Path) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case("wav") || e.eq_ignore_ascii_case("zip"))
}

pub fn install(paths: &[PathBuf], dir: &Path) -> Result<usize, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut copied = 0;
    for p in paths {
        let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        match ext.as_str() {
            "wav" => {
                let name = p.file_name().ok_or("no file name")?;
                std::fs::copy(p, dir.join(name)).map_err(|e| e.to_string())?;
                copied += 1;
            }
            "zip" => copied += install_zip(&std::fs::read(p).map_err(|e| e.to_string())?, dir)?,
            _ => {}
        }
    }
    Ok(copied)
}

/// The WAV files of a zip (its folders dropped), copied into `dir`.
pub fn install_zip(bytes: &[u8], dir: &Path) -> Result<usize, String> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let mut copied = 0;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        let path = entry.enclosed_name().unwrap_or_default();
        let Some(name) = path.file_name().map(|n| n.to_string_lossy().to_string()) else { continue };
        if entry.is_dir() || !name.to_lowercase().ends_with(".wav") || name.starts_with('.') {
            continue;
        }
        let mut data = Vec::new();
        std::io::Read::read_to_end(&mut entry, &mut data).map_err(|e| e.to_string())?;
        // Only sounds go in.
        if decode_wav(&data).is_err() {
            continue;
        }
        std::fs::write(dir.join(&name), data).map_err(|e| e.to_string())?;
        copied += 1;
    }
    Ok(copied)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(rate: u32, seconds: f32) -> Vec<f32> {
        (0..(rate as f32 * seconds) as usize).map(|i| (i as f32 * 0.05).sin() * 0.5).collect()
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ge-pack-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn wav_files_are_read_whatever_their_format() {
        let mono = encode_wav(&tone(22_050, 0.1), 22_050);
        let clip = decode_wav(&mono).unwrap();
        assert_eq!(clip.rate, 22_050);
        assert_eq!(clip.samples.len(), 2205 * 2, "made stereo");
        assert!((clip.samples[40] - clip.samples[41]).abs() < 1e-6);
        assert!((clip.seconds() - 0.1).abs() < 1e-3);
        // A stereo 8-bit one, with a chunk before the sound and an odd one.
        let mut wav = Vec::new();
        wav.extend(b"RIFF\0\0\0\0WAVEfmt ");
        wav.extend(16u32.to_le_bytes());
        wav.extend([1, 0, 2, 0]);
        wav.extend(8000u32.to_le_bytes());
        wav.extend(16000u32.to_le_bytes());
        wav.extend([2, 0, 8, 0]);
        wav.extend(b"LIST");
        wav.extend(3u32.to_le_bytes());
        wav.extend([1, 2, 3, 0]);
        wav.extend(b"data");
        wav.extend(4u32.to_le_bytes());
        wav.extend([255, 0, 128, 128]);
        let clip = decode_wav(&wav).unwrap();
        assert_eq!(clip.samples.len(), 4);
        assert!(clip.samples[0] > 0.98 && clip.samples[1] < -0.98 && clip.samples[2].abs() < 1e-6);
        assert!(decode_wav(b"not a sound at all").is_err());
    }

    #[test]
    fn cues_find_their_file_chosen_by_name_or_by_sonic_1_number() {
        let files: Vec<String> = ["S1_A0.wav", "s1_b5.WAV", "ring.wav", "my boing.wav"].map(String::from).to_vec();
        let none = Choices::default();
        assert_eq!(file_for(Cue::Jump, &files, &none), Some(("S1_A0.wav".into(), Found::Sonic1)));
        // Named after it beats Sonic 1's.
        assert_eq!(file_for(Cue::Ring, &files, &none), Some(("ring.wav".into(), Found::Named)));
        assert_eq!(file_for(Cue::Rev, &files, &none), None, "Sonic 1 has no spin dash");
        let mut chosen = Choices::default();
        chosen.0.insert("spring".into(), "my boing.wav".into());
        chosen.0.insert("jump".into(), String::new());
        assert_eq!(file_for(Cue::Spring, &files, &chosen), Some(("my boing.wav".into(), Found::Chosen)));
        assert_eq!(file_for(Cue::Jump, &files, &chosen), None, "the game's own, as chosen");
        // Every cue has a name of its own, and the ones with no sound of
        // the game's are the ones a pack brings.
        let keys: std::collections::HashSet<&str> = Cue::ALL.iter().map(|c| c.key()).collect();
        assert_eq!(keys.len(), Cue::ALL.len());
        assert!(Cue::ALL.iter().all(|c| Cue::from_key(c.key()) == Some(*c)));
        assert!(Cue::Shield.fallback().is_none() && Cue::Jump.fallback() == Some(Sound::Jump));
    }

    #[test]
    fn packs_are_installed_from_zips_and_loaded() {
        let dir = scratch("install");
        // A zip with a folder, a sound, something else and a broken sound.
        let mut buf = std::io::Cursor::new(Vec::new());
        {
            let mut zip = zip::ZipWriter::new(&mut buf);
            let opts = zip::write::SimpleFileOptions::default();
            zip.add_directory("Pack/", opts).unwrap();
            zip.start_file("Pack/S1_A0.wav", opts).unwrap();
            std::io::Write::write_all(&mut zip, &encode_wav(&tone(11_025, 0.05), 11_025)).unwrap();
            zip.start_file("Pack/Readme.txt", opts).unwrap();
            std::io::Write::write_all(&mut zip, b"hello").unwrap();
            zip.start_file("Pack/broken.wav", opts).unwrap();
            std::io::Write::write_all(&mut zip, b"RIFF").unwrap();
            zip.finish().unwrap();
        }
        assert_eq!(install_zip(buf.get_ref(), &dir).unwrap(), 1);
        assert_eq!(files_in(&dir), vec!["S1_A0.wav".to_string()]);
        let pack = SoundPack::from_dir(&dir);
        assert!(pack.clips.contains_key(&Cue::Jump) && pack.by_sonic1_number() == 1);
        // Chosen in the studio: the game's own jump.
        let mut chosen = Choices::default();
        chosen.0.insert("jump".into(), String::new());
        chosen.write(&dir).unwrap();
        assert_eq!(Choices::read(&dir), chosen);
        assert!(SoundPack::from_dir(&dir).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
