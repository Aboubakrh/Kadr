use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EncoderId {
    #[serde(rename = "h264_nvenc")]
    Nvenc,
    #[serde(rename = "h264_qsv")]
    Qsv,
    #[serde(rename = "h264_vaapi")]
    Vaapi,
    #[serde(rename = "h264_videotoolbox")]
    VideoToolbox,
    #[serde(rename = "libx264")]
    Libx264,
}

impl EncoderId {
    /// Ordre de préférence : accélération matérielle d'abord, logiciel en dernier recours.
    pub const PRIORITY: [EncoderId; 5] = [
        EncoderId::Nvenc,
        EncoderId::Qsv,
        EncoderId::Vaapi,
        EncoderId::VideoToolbox,
        EncoderId::Libx264,
    ];

    pub fn ffmpeg_name(self) -> &'static str {
        match self {
            EncoderId::Nvenc => "h264_nvenc",
            EncoderId::Qsv => "h264_qsv",
            EncoderId::Vaapi => "h264_vaapi",
            EncoderId::VideoToolbox => "h264_videotoolbox",
            EncoderId::Libx264 => "libx264",
        }
    }

    pub fn is_hardware(self) -> bool {
        self != EncoderId::Libx264
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EncoderPreference {
    #[default]
    Auto,
    Fixed(EncoderId),
}

const AUTO: &str = "auto";

impl Serialize for EncoderPreference {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            EncoderPreference::Auto => serializer.serialize_str(AUTO),
            EncoderPreference::Fixed(id) => id.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for EncoderPreference {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        if value == AUTO {
            return Ok(EncoderPreference::Auto);
        }
        EncoderId::PRIORITY
            .into_iter()
            .find(|id| id.ffmpeg_name() == value)
            .map(EncoderPreference::Fixed)
            .ok_or_else(|| serde::de::Error::custom(format!("encodeur inconnu : {value}")))
    }
}

/// Choisit l'encodeur effectif ; `libx264` sert de repli s'il n'y a rien de mieux.
pub fn select_encoder(preference: EncoderPreference, available: &[EncoderId]) -> EncoderId {
    match preference {
        EncoderPreference::Fixed(id) if available.contains(&id) => id,
        _ => EncoderId::PRIORITY
            .into_iter()
            .find(|id| available.contains(id))
            .unwrap_or(EncoderId::Libx264),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_hardware_in_priority_order() {
        let available = [EncoderId::Libx264, EncoderId::Vaapi, EncoderId::Qsv];
        assert_eq!(select_encoder(EncoderPreference::Auto, &available), EncoderId::Qsv);
    }

    #[test]
    fn falls_back_to_libx264() {
        assert_eq!(select_encoder(EncoderPreference::Auto, &[]), EncoderId::Libx264);
        let fixed = EncoderPreference::Fixed(EncoderId::Nvenc);
        assert_eq!(select_encoder(fixed, &[EncoderId::Libx264]), EncoderId::Libx264);
    }

    #[test]
    fn honours_available_fixed_choice() {
        let fixed = EncoderPreference::Fixed(EncoderId::Vaapi);
        assert_eq!(select_encoder(fixed, &[EncoderId::Nvenc, EncoderId::Vaapi]), EncoderId::Vaapi);
    }

    #[test]
    fn serializes_like_the_frontend() {
        assert_eq!(serde_json::to_string(&EncoderPreference::Auto).ok(), Some("\"auto\"".into()));
        let parsed: EncoderPreference = serde_json::from_str("\"h264_qsv\"").expect("json");
        assert_eq!(parsed, EncoderPreference::Fixed(EncoderId::Qsv));
    }
}
