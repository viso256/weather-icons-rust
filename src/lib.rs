#![no_std]

#[cfg(any(
    feature = "forecast-io",
    feature = "owm",
    feature = "wmo",
    feature = "wu",
    feature = "yahoo"
))]
pub mod mappings;
