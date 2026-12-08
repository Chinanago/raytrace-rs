use crate::Result;
use crate::model::{Material, PreparedScene};
use std::collections::hash_map::Entry;
use std::sync::Arc;

/// Immutable flat lookup table of `(n, absorption)` for discrete source wavelengths.
/// Shared across all worker threads without copies or SipHash.
#[derive(Clone, Debug, Default)]
pub(crate) struct PrecomputedOptics {
    stride: usize,
    mask: usize,
    /// Open-addressing slots: `(wavelength_bits, offset_in_values)`. `0` marks an empty slot
    /// (positive finite wavelengths never have the all-zero bit pattern).
    slots: Arc<[(u64, usize)]>,
    values: Arc<[(f64, f64)]>,
}

impl PrecomputedOptics {
    pub(crate) fn build(materials: &[Material], wavelengths: &[f64]) -> Self {
        let stride = materials.len();
        if stride == 0 || wavelengths.is_empty() {
            return Self::default();
        }
        let mut unique_bits: Vec<u64> = Vec::new();
        for &w in wavelengths {
            let bits = w.to_bits();
            if bits != 0 && !unique_bits.contains(&bits) {
                unique_bits.push(bits);
                if unique_bits.len() >= 4096 {
                    break;
                }
            }
        }
        if unique_bits.is_empty() {
            return Self::default();
        }
        let table_len = (unique_bits.len() * 2).next_power_of_two().max(8);
        let mask = table_len - 1;
        let mut slots = vec![(0u64, 0usize); table_len];
        let mut values = Vec::with_capacity(unique_bits.len() * stride);
        for bits in unique_bits {
            let w = f64::from_bits(bits);
            let offset = values.len();
            let mut ok = true;
            for m in materials {
                if let (Some(n), Some(abs)) = (m.index(w), m.absorption_at(w)) {
                    values.push((n, abs));
                } else {
                    ok = false;
                    break;
                }
            }
            if !ok {
                values.truncate(offset);
                continue;
            }
            let mut idx = Self::hash(bits) & mask;
            while slots[idx].0 != 0 {
                idx = (idx + 1) & mask;
            }
            slots[idx] = (bits, offset);
        }
        Self {
            stride,
            mask,
            slots: Arc::from(slots),
            values: Arc::from(values),
        }
    }

    #[inline(always)]
    fn hash(bits: u64) -> usize {
        // Fast multiplicative mix for f64 bit patterns.
        let h = bits.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        (h ^ (h >> 32)) as usize
    }

    #[inline(always)]
    pub(crate) fn get(&self, wavelength: f64) -> Option<&[(f64, f64)]> {
        if self.slots.is_empty() {
            return None;
        }
        let key = wavelength.to_bits();
        let mut idx = Self::hash(key) & self.mask;
        loop {
            let (slot_key, offset) = self.slots[idx];
            if slot_key == key {
                return Some(&self.values[offset..offset + self.stride]);
            }
            if slot_key == 0 {
                return None;
            }
            idx = (idx + 1) & self.mask;
        }
    }
}

pub(super) struct OpticalCache {
    primary_key: u64,
    primary: Vec<(f64, f64)>,
    other: std::collections::HashMap<u64, Vec<(f64, f64)>>,
    uncached_key: u64,
    uncached: Vec<(f64, f64)>,
    capacity: usize,
}
impl OpticalCache {
    pub(super) fn new(scene: &PreparedScene) -> Self {
        Self {
            // Positive finite wavelengths cannot have the all-zero bit pattern.
            primary_key: 0,
            primary: Vec::new(),
            other: std::collections::HashMap::new(),
            uncached_key: 0,
            uncached: Vec::new(),
            // Bound cached material data to ~64 KiB per chunk, up to 256 wavelengths.
            capacity: (65536 / (scene.spec.materials.len().max(1) * size_of::<(f64, f64)>()))
                .clamp(1, 256),
        }
    }
    /// `launch` is the ray id used to report a wavelength outside a material's range.
    pub(super) fn get(
        &mut self,
        scene: &PreparedScene,
        wavelength: f64,
        launch: u64,
    ) -> Result<&[(f64, f64)]> {
        let key = wavelength.to_bits();
        if key == self.primary_key {
            return Ok(&self.primary);
        }
        if self.primary.is_empty() {
            self.primary = evaluate_optics(scene, wavelength, launch).collect::<Result<_>>()?;
            self.primary_key = key;
            return Ok(&self.primary);
        }
        if self.other.len() + 1 < self.capacity {
            match self.other.entry(key) {
                Entry::Occupied(entry) => Ok(entry.into_mut()),
                Entry::Vacant(entry) => Ok(entry
                    .insert(evaluate_optics(scene, wavelength, launch).collect::<Result<_>>()?)),
            }
        } else if let Some(optics) = self.other.get(&key) {
            Ok(optics)
        } else if key == self.uncached_key {
            Ok(&self.uncached)
        } else {
            // Preserve exact wavelength evaluation beyond the cache budget; reuse storage.
            self.uncached.clear();
            for optics in evaluate_optics(scene, wavelength, launch) {
                self.uncached.push(optics?);
            }
            self.uncached_key = key;
            Ok(&self.uncached)
        }
    }
}

pub(super) fn evaluate_optics(
    scene: &PreparedScene,
    wavelength: f64,
    launch: u64,
) -> impl Iterator<Item = Result<(f64, f64)>> + '_ {
    // Every branch keeps its launch wavelength; evaluate dispersion and spectral
    // absorption once per material, rather than on every internal reflection.
    scene
        .spec
        .materials
        .iter()
        .enumerate()
        .map(
            move |(material, m)| match (m.index(wavelength), m.absorption_at(wavelength)) {
                (Some(index), Some(absorption)) => Ok((index, absorption)),
                _ => Err(crate::Error::Wavelength {
                    material,
                    wavelength_um: wavelength,
                    launch,
                }),
            },
        )
}
