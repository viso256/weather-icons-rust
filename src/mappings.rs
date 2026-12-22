#[cfg(feature = "forecast-io")]
pub mod forecast_io;

#[cfg(feature = "owm")]
pub mod owm;

#[cfg(feature = "wmo")]
pub mod wmo4680;

#[cfg(feature = "wu")]
pub mod wunderground;

#[cfg(feature = "yahoo")]
pub mod yahoo;
