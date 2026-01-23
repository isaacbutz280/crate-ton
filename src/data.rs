//! This module contains the data structures used in the application.

use serde::{Deserialize, Serialize};
use bitflags::bitflags;

/// Represents a single entry in the fertility chart.
#[derive(Default, Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct FertilityEntry {
    pub date: String,
    pub discharge: Discharge,
    pub descriptors: DischargeDescriptors,
    pub frequency: Option<Frequency>,
    pub intercourse: bool,
    pub notes: String,
}

/// Represents the entire fertility chart data.
// PERF: For a large number of entries, a Vec might not be the most efficient data structure.
// A different data structure like a HashMap or a custom data structure that can handle sparse data
// might be more efficient.
#[derive(Default, Serialize, Deserialize, PartialEq)]
pub struct ChartData {
    pub entries: Vec<Option<FertilityEntry>>,
}

/// Represents the type of discharge.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub enum Discharge {
    #[default]
    Zero,
    Two,
    Four,
    Six,
    Eight,
    Ten,
    H,
    M,
    L,
    VL,
    B,
}

bitflags! {
    /// Represents the descriptors for the discharge.
    #[derive(Serialize, Deserialize, Default, Clone, Copy, Debug, PartialEq)]
    pub struct DischargeDescriptors: u32 {
        const C = 0b00000001;
        const K = 0b00000010;
        const L = 0b00000100;
        const W = 0b00001000;
        const B_DESC = 0b00010000;
        const G = 0b00100000;
        const P = 0b01000000;
        const R = 0b10000000;
        const Y = 0b100000000;
        const DL = 0b1000000000;
        const SL = 0b10000000000;
        const WL = 0b100000000000;
    }
}

/// Represents the frequency of discharge.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Frequency {
    OneX,
    TwoX,
    ThreeX,
    AD,
}
