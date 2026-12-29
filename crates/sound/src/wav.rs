//! A WAV writer: sixteen-bit mono or stereo and with no dependencies.
//! For the sheet, and for the game, whose mixer decodes exactly this.

use crate::synth::RATE;

/// The bytes of a `.wav` file holding `samples` (each in `-1..1`).
pub fn encode(samples: &[f32]) -> Vec<u8> {
    pcm(samples, 1)
}

/// Interleaved left, right PCM for listening to the review mix.
pub fn stereo(samples: &[f32]) -> Vec<u8> {
    assert_eq!(samples.len() % 2, 0);
    pcm(samples, 2)
}

fn pcm(samples: &[f32], channels: u16) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2 * u32::from(channels)).to_le_bytes()); // bytes per second
    out.extend_from_slice(&(channels * 2).to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn two_channels_share_the_same_sample_clock() {
        let bytes = super::stereo(&[0.25, -0.5, 0., 0.75]);
        assert_eq!(&bytes[22..24], &2u16.to_le_bytes());
        assert_eq!(&bytes[28..32], &(super::RATE * 4).to_le_bytes());
        assert_eq!(&bytes[32..34], &4u16.to_le_bytes());
        assert_eq!(&bytes[40..44], &8u32.to_le_bytes());
        assert_eq!(&bytes[46..48], &(-16383i16).to_le_bytes());
    }

    #[test]
    fn the_header_is_forty_four_bytes_and_the_sizes_agree() {
        let bytes = super::encode(&[0.0, 0.5, -0.5]);
        assert_eq!(bytes.len(), 44 + 6);
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(bytes[4..8].try_into().unwrap()), 36 + 6);
        assert_eq!(&bytes[36..40], b"data");
        assert_eq!(u32::from_le_bytes(bytes[40..44].try_into().unwrap()), 6);
        assert_eq!(i16::from_le_bytes(bytes[46..48].try_into().unwrap()), 16383);
    }
}
