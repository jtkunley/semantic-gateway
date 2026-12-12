//! Simulated money — USD full-charge amounts only (BIL-005, BIL-012, D-03).

use std::fmt;

/// Currency catalog for the initial simulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Currency {
    Usd,
}

impl Currency {
    pub fn code(self) -> &'static str {
        match self {
            Currency::Usd => "USD",
        }
    }
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// Non-negative amount in minor units (cents for USD).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Money {
    minor_units: u64,
    currency: Currency,
}

impl Money {
    pub fn new(minor_units: u64, currency: Currency) -> Self {
        Self {
            minor_units,
            currency,
        }
    }

    pub fn usd_cents(cents: u64) -> Self {
        Self::new(cents, Currency::Usd)
    }

    pub fn minor_units(self) -> u64 {
        self.minor_units
    }

    pub fn currency(self) -> Currency {
        self.currency
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let major = self.minor_units / 100;
        let minor = self.minor_units % 100;
        write!(f, "{}.{:02} {}", major, minor, self.currency)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_usd() {
        assert_eq!(Money::usd_cents(1999).to_string(), "19.99 USD");
    }
}
