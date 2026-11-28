use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::model::{
    BacklogEntry, BackgroundId, CharacterForm, CharacterId, ChoiceAccent, ChoiceOption,
    SpritePlacement, SpriteSlot, StoryNode, StoryProject, WeatherFx,
};

const SAVE_MAGIC: &[u8; 8] = b"CB4SAVE\0";
const PROJ_MAGIC: &[u8; 8] = b"CB4PROJ\0";
const FORMAT_VERSION: u16 = 1;

pub const MAX_MANUAL_SLOTS: u8 = 6;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveSlotData {
    pub slot_index: u8,
    pub saved_unix_secs: u64,
    pub chapter: u8,
    pub chapter_title: String,
    pub current_node_id: String,
    pub speaker_preview: String,
    pub text_preview: String,
    pub flags: Vec<String>,
    pub visited_nodes: Vec<String>,
    pub backlog: Vec<BacklogEntry>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveSlotInfo {
    pub slot_index: u8,
    pub saved_unix_secs: u64,
    pub chapter: u8,
    pub chapter_title: String,
    pub speaker_preview: String,
    pub text_preview: String,
    pub file_bytes: usize,
}

#[derive(Clone, Debug)]
pub struct SaveManager {
    base_dir: PathBuf,
}

impl SaveManager {
    pub fn new(base_dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&base_dir);
        Self { base_dir }
    }

    pub fn base_dir(&self) -> &Path {
        &self.base_dir
    }

    fn slot_path(&self, slot: u8) -> PathBuf {
        self.base_dir.join(format!("slot_{slot}.cb4bin"))
    }

    fn custom_story_path(&self) -> PathBuf {
        self.base_dir.join("custom_story.cb4proj")
    }

    pub fn now_unix_secs() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    pub fn save_slot(&self, data: &SaveSlotData) -> Result<usize, String> {
        fs::create_dir_all(&self.base_dir)
            .map_err(|e| format!("Не удалось создать папку сохранений: {e}"))?;
        let bytes = encode_save_slot(data)?;
        let len = bytes.len();
        let path = self.slot_path(data.slot_index);
        let tmp = self.base_dir.join(format!("slot_{}.tmp", data.slot_index));
        fs::write(&tmp, &bytes).map_err(|e| format!("Ошибка записи бинарного сохранения: {e}"))?;
        fs::rename(&tmp, &path)
            .map_err(|e| format!("Ошибка фиксации бинарного файла сохранения: {e}"))?;
        Ok(len)
    }

    pub fn load_slot(&self, slot: u8) -> Result<SaveSlotData, String> {
        let path = self.slot_path(slot);
        let bytes =
            fs::read(&path).map_err(|e| format!("Не удалось прочитать слот {slot}: {e}"))?;
        decode_save_slot(&bytes)
    }

    pub fn delete_slot(&self, slot: u8) -> Result<(), String> {
        let path = self.slot_path(slot);
        if path.exists() {
            fs::remove_file(&path).map_err(|e| format!("Ошибка удаления слота {slot}: {e}"))?;
        }
        Ok(())
    }

    pub fn list_slots(&self) -> Vec<Option<SaveSlotInfo>> {
        let mut out = Vec::with_capacity((MAX_MANUAL_SLOTS + 1) as usize);
        for slot in 0..=MAX_MANUAL_SLOTS {
            let path = self.slot_path(slot);
            if !path.exists() {
                out.push(None);
                continue;
            }
            match fs::read(&path) {
                Ok(bytes) => match decode_save_slot(&bytes) {
                    Ok(data) => out.push(Some(SaveSlotInfo {
                        slot_index: data.slot_index,
                        saved_unix_secs: data.saved_unix_secs,
                        chapter: data.chapter,
                        chapter_title: data.chapter_title,
                        speaker_preview: data.speaker_preview,
                        text_preview: data.text_preview,
                        file_bytes: bytes.len(),
                    })),
                    Err(_) => out.push(None),
                },
                Err(_) => out.push(None),
            }
        }
        out
    }

    pub fn save_custom_story(&self, story: &StoryProject) -> Result<usize, String> {
        fs::create_dir_all(&self.base_dir)
            .map_err(|e| format!("Не удалось создать папку проекта: {e}"))?;
        let bytes = encode_story_project(story)?;
        let len = bytes.len();
        let path = self.custom_story_path();
        let tmp = self.base_dir.join("custom_story.tmp");
        fs::write(&tmp, &bytes).map_err(|e| format!("Ошибка записи бинарного проекта: {e}"))?;
        fs::rename(&tmp, &path)
            .map_err(|e| format!("Ошибка сохранения бинарного проекта: {e}"))?;
        Ok(len)
    }

    pub fn load_custom_story(&self) -> Result<Option<StoryProject>, String> {
        let path = self.custom_story_path();
        if !path.exists() {
            return Ok(None);
        }
        let bytes =
            fs::read(&path).map_err(|e| format!("Не удалось прочитать custom_story.cb4proj: {e}"))?;
        decode_story_project(&bytes).map(Some)
    }

    pub fn delete_custom_story(&self) -> Result<(), String> {
        let path = self.custom_story_path();
        if path.exists() {
            fs::remove_file(&path).map_err(|e| format!("Ошибка сброса проекта: {e}"))?;
        }
        Ok(())
    }

    pub fn has_custom_story(&self) -> bool {
        self.custom_story_path().exists()
    }
}

fn fnv1a_64(data: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in data {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

struct BinWriter {
    buf: Vec<u8>,
}

impl BinWriter {
    fn new() -> Self {
        Self {
            buf: Vec::with_capacity(1024),
        }
    }

    fn write_bytes(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }

    fn write_u8(&mut self, v: u8) {
        self.buf.push(v);
    }

    fn write_bool(&mut self, v: bool) {
        self.buf.push(if v { 1 } else { 0 });
    }

    fn write_u16(&mut self, v: u16) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    fn write_u32(&mut self, v: u32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    fn write_u64(&mut self, v: u64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    fn write_str(&mut self, s: &str) -> Result<(), String> {
        let len = u32::try_from(s.len()).map_err(|_| "Строка превышает лимит u32".to_owned())?;
        self.write_u32(len);
        self.write_bytes(s.as_bytes());
        Ok(())
    }

    fn write_opt_str(&mut self, opt: &Option<String>) -> Result<(), String> {
        match opt {
            Some(s) => {
                self.write_bool(true);
                self.write_str(s)?;
            }
            None => self.write_bool(false),
        }
        Ok(())
    }

    fn finish_with_checksum(mut self) -> Vec<u8> {
        let checksum = fnv1a_64(&self.buf);
        self.write_u64(checksum);
        self.buf
    }
}

struct BinReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> BinReader<'a> {
    fn new_verified(raw: &'a [u8], expected_magic: &[u8; 8]) -> Result<Self, String> {
        if raw.len() < 8 + 2 + 8 {
            return Err("Бинарный файл повреждён: слишком короткий".to_owned());
        }
        let payload_len = raw.len() - 8;
        let payload = &raw[..payload_len];
        let stored_sum = u64::from_le_bytes(
            raw[payload_len..]
                .try_into()
                .map_err(|_| "Ошибка чтения контрольной суммы".to_owned())?,
        );
        let actual_sum = fnv1a_64(payload);
        if stored_sum != actual_sum {
            return Err("Контрольная сумма бинарного файла не совпадает".to_owned());
        }

        let mut reader = Self {
            data: payload,
            pos: 0,
        };
        let magic = reader.read_exact(8)?;
        if magic != expected_magic {
            return Err("Неверный заголовок бинарного файла".to_owned());
        }
        let version = reader.read_u16()?;
        if version != FORMAT_VERSION {
            return Err(format!("Неподдерживаемая версия формата: {version}"));
        }
        Ok(reader)
    }

    fn read_exact(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.pos + n > self.data.len() {
            return Err("Неожиданный конец бинарного потока".to_owned());
        }
        let slice = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(slice)
    }

    fn read_u8(&mut self) -> Result<u8, String> {
        Ok(self.read_exact(1)?[0])
    }

    fn read_bool(&mut self) -> Result<bool, String> {
        Ok(self.read_u8()? != 0)
    }

    fn read_u16(&mut self) -> Result<u16, String> {
        let bytes: [u8; 2] = self
            .read_exact(2)?
            .try_into()
            .map_err(|_| "Ошибка чтения u16".to_owned())?;
        Ok(u16::from_le_bytes(bytes))
    }

    fn read_u32(&mut self) -> Result<u32, String> {
        let bytes: [u8; 4] = self
            .read_exact(4)?
            .try_into()
            .map_err(|_| "Ошибка чтения u32".to_owned())?;
        Ok(u32::from_le_bytes(bytes))
    }

    fn read_u64(&mut self) -> Result<u64, String> {
        let bytes: [u8; 8] = self
            .read_exact(8)?
            .try_into()
            .map_err(|_| "Ошибка чтения u64".to_owned())?;
        Ok(u64::from_le_bytes(bytes))
    }

    fn read_str(&mut self) -> Result<String, String> {
        let len = self.read_u32()? as usize;
        let bytes = self.read_exact(len)?;
        String::from_utf8(bytes.to_vec()).map_err(|_| "Невалидная UTF-8 строка".to_owned())
    }

    fn read_opt_str(&mut self) -> Result<Option<String>, String> {
        if self.read_bool()? {
            Ok(Some(self.read_str()?))
        } else {
            Ok(None)
        }
    }
}

pub fn encode_save_slot(data: &SaveSlotData) -> Result<Vec<u8>, String> {
    let mut w = BinWriter::new();
    w.write_bytes(SAVE_MAGIC);
    w.write_u16(FORMAT_VERSION);

    w.write_u8(data.slot_index);
    w.write_u64(data.saved_unix_secs);
    w.write_u8(data.chapter);
    w.write_str(&data.chapter_title)?;
    w.write_str(&data.current_node_id)?;
    w.write_str(&data.speaker_preview)?;
    w.write_str(&data.text_preview)?;

    let flag_count = u32::try_from(data.flags.len()).map_err(|_| "Слишком много флагов")?;
    w.write_u32(flag_count);
    for f in &data.flags {
        w.write_str(f)?;
    }

    let visited_count =
        u32::try_from(data.visited_nodes.len()).map_err(|_| "Слишком много узлов")?;
    w.write_u32(visited_count);
    for v in &data.visited_nodes {
        w.write_str(v)?;
    }

    let backlog_count =
        u32::try_from(data.backlog.len()).map_err(|_| "Слишком длинная история")?;
    w.write_u32(backlog_count);
    for b in &data.backlog {
        w.write_u8(b.chapter);
        w.write_u8(b.speaker as u8);
        w.write_str(&b.text)?;
    }

    Ok(w.finish_with_checksum())
}

pub fn decode_save_slot(raw: &[u8]) -> Result<SaveSlotData, String> {
    let mut r = BinReader::new_verified(raw, SAVE_MAGIC)?;
    let slot_index = r.read_u8()?;
    let saved_unix_secs = r.read_u64()?;
    let chapter = r.read_u8()?;
    let chapter_title = r.read_str()?;
    let current_node_id = r.read_str()?;
    let speaker_preview = r.read_str()?;
    let text_preview = r.read_str()?;

    let flag_count = r.read_u32()? as usize;
    let mut flags = Vec::with_capacity(flag_count.min(1024));
    for _ in 0..flag_count {
        flags.push(r.read_str()?);
    }

    let visited_count = r.read_u32()? as usize;
    let mut visited_nodes = Vec::with_capacity(visited_count.min(4096));
    for _ in 0..visited_count {
        visited_nodes.push(r.read_str()?);
    }

    let backlog_count = r.read_u32()? as usize;
    let mut backlog = Vec::with_capacity(backlog_count.min(4096));
    for _ in 0..backlog_count {
        let ch = r.read_u8()?;
        let speaker = CharacterId::from_u8(r.read_u8()?);
        let text = r.read_str()?;
        backlog.push(BacklogEntry {
            chapter: ch,
            speaker,
            text,
        });
    }

    Ok(SaveSlotData {
        slot_index,
        saved_unix_secs,
        chapter,
        chapter_title,
        current_node_id,
        speaker_preview,
        text_preview,
        flags,
        visited_nodes,
        backlog,
    })
}

pub fn encode_story_project(proj: &StoryProject) -> Result<Vec<u8>, String> {
    let mut w = BinWriter::new();
    w.write_bytes(PROJ_MAGIC);
    w.write_u16(FORMAT_VERSION);

    w.write_str(&proj.title)?;
    w.write_str(&proj.start_node)?;

    let node_count = u32::try_from(proj.nodes.len()).map_err(|_| "Слишком много сцен")?;
    w.write_u32(node_count);

    for node in &proj.nodes {
        w.write_str(&node.id)?;
        w.write_u8(node.chapter);
        w.write_str(&node.chapter_title)?;
        w.write_u8(node.background as u8);
        w.write_u8(node.fx as u8);

        let sprite_count =
            u32::try_from(node.sprites.len()).map_err(|_| "Слишком много спрайтов")?;
        w.write_u32(sprite_count);
        for sp in &node.sprites {
            w.write_u8(sp.character as u8);
            w.write_u8(sp.slot as u8);
            w.write_u8(sp.form as u8);
            w.write_bool(sp.highlighted);
        }

        w.write_u8(node.speaker as u8);
        w.write_str(&node.text)?;

        let choice_count =
            u32::try_from(node.choices.len()).map_err(|_| "Слишком много выборов")?;
        w.write_u32(choice_count);
        for ch in &node.choices {
            w.write_str(&ch.label)?;
            w.write_str(&ch.target_node)?;
            w.write_opt_str(&ch.set_flag)?;
            w.write_opt_str(&ch.required_flag)?;
            w.write_u8(ch.accent as u8);
        }

        w.write_opt_str(&node.next_node)?;
        w.write_opt_str(&node.set_flag_on_enter)?;
        w.write_bool(node.is_ending);
    }

    Ok(w.finish_with_checksum())
}

pub fn decode_story_project(raw: &[u8]) -> Result<StoryProject, String> {
    let mut r = BinReader::new_verified(raw, PROJ_MAGIC)?;
    let title = r.read_str()?;
    let start_node = r.read_str()?;

    let node_count = r.read_u32()? as usize;
    let mut nodes = Vec::with_capacity(node_count.min(4096));
    for _ in 0..node_count {
        let id = r.read_str()?;
        let chapter = r.read_u8()?;
        let chapter_title = r.read_str()?;
        let background = BackgroundId::from_u8(r.read_u8()?);
        let fx = WeatherFx::from_u8(r.read_u8()?);

        let sprite_count = r.read_u32()? as usize;
        let mut sprites = Vec::with_capacity(sprite_count.min(16));
        for _ in 0..sprite_count {
            let character = CharacterId::from_u8(r.read_u8()?);
            let slot = SpriteSlot::from_u8(r.read_u8()?);
            let form = CharacterForm::from_u8(r.read_u8()?);
            let highlighted = r.read_bool()?;
            sprites.push(SpritePlacement {
                character,
                slot,
                form,
                highlighted,
            });
        }

        let speaker = CharacterId::from_u8(r.read_u8()?);
        let text = r.read_str()?;

        let choice_count = r.read_u32()? as usize;
        let mut choices = Vec::with_capacity(choice_count.min(32));
        for _ in 0..choice_count {
            let label = r.read_str()?;
            let target_node = r.read_str()?;
            let set_flag = r.read_opt_str()?;
            let required_flag = r.read_opt_str()?;
            let accent = ChoiceAccent::from_u8(r.read_u8()?);
            choices.push(ChoiceOption {
                label,
                target_node,
                set_flag,
                required_flag,
                accent,
            });
        }

        let next_node = r.read_opt_str()?;
        let set_flag_on_enter = r.read_opt_str()?;
        let is_ending = r.read_bool()?;

        nodes.push(StoryNode {
            id,
            chapter,
            chapter_title,
            background,
            fx,
            sprites,
            speaker,
            text,
            choices,
            next_node,
            set_flag_on_enter,
            is_ending,
        });
    }

    Ok(StoryProject {
        title,
        start_node,
        nodes,
    })
}

pub fn format_timestamp_short(unix_secs: u64) -> String {
    if unix_secs == 0 {
        return "только что".to_owned();
    }
    let secs_in_day = unix_secs % 86_400;
    let h = secs_in_day / 3600;
    let m = (secs_in_day % 3600) / 60;
    let days = unix_secs / 86_400;
    format!("День #{days} · {h:02}:{m:02} UTC")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story_cb4::build_cb4_story;

    #[test]
    fn binary_save_roundtrip_and_checksum() {
        let save = SaveSlotData {
            slot_index: 2,
            saved_unix_secs: 1_760_000_123,
            chapter: 4,
            chapter_title: "Глава 4 - Война".to_owned(),
            current_node_id: "ch4_santa_snow".to_owned(),
            speaker_preview: "Дед Мороз (Санта)".to_owned(),
            text_preview: "Снег засыпал злые белые копии!".to_owned(),
            flags: vec!["human_form_seen".to_owned(), "santa_ally".to_owned()],
            visited_nodes: vec!["ch1_intro".to_owned(), "ch4_santa_snow".to_owned()],
            backlog: vec![BacklogEntry {
                chapter: 4,
                speaker: CharacterId::Santa,
                text: "Получайте снежную лавину!".to_owned(),
            }],
        };

        let mut encoded = encode_save_slot(&save).expect("encode save");
        let decoded = decode_save_slot(&encoded).expect("decode save");
        assert_eq!(save, decoded);

        // Corrupt a byte in payload and verify checksum fails
        encoded[12] ^= 0xFF;
        assert!(decode_save_slot(&encoded).is_err());
    }

    #[test]
    fn binary_story_project_roundtrip() {
        let story = build_cb4_story();
        let encoded = encode_story_project(&story).expect("encode story");
        let decoded = decode_story_project(&encoded).expect("decode story");
        assert_eq!(story, decoded);
    }
}
