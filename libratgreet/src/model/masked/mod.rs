use zeroize::Zeroize;

/// A string that may show as something else (a user name shown as a display name).
#[derive(Default)]
pub struct MaskedString {
    /// The value.
    pub value: String,
    /// What shows instead, if anything.
    pub mask: Option<String>,
}

impl MaskedString {
    /// `value`, shown as `mask`.
    pub fn from(value: String, mask: Option<String>) -> MaskedString {
        MaskedString { value, mask }
    }

    /// What shows: the mask, else the value.
    pub fn get(&self) -> &str {
        match self.mask {
            Some(ref mask) => mask,
            None => &self.value,
        }
    }

    /// Wipes both and drops the mask.
    pub fn zeroize(&mut self) {
        self.value.zeroize();

        if let Some(ref mut mask) = self.mask {
            mask.zeroize();
        }

        self.mask = None;
    }
}

#[cfg(test)]
mod tests;
