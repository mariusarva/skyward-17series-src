//! What is wrong with the second system, said plainly enough to read in the
//! log and short enough to put on the page: whether what Skyward kept of it
//! can still be read where it kept it, which is what decides whether it can
//! start at all.
//!
//! The checks themselves live where the partition is, in `install`, and this
//! is only what they answer with: a list of what they found, in the order it
//! matters.

/// What was found wrong. Empty when nothing was.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Health {
    pub problems: Vec<String>,
}

impl Health {
    /// Nothing was found wrong.
    pub fn ok(&self) -> bool {
        self.problems.is_empty()
    }

    /// What to put on the page: the problems one after another, and nothing
    /// where there are none.
    pub fn said(&self) -> Option<String> {
        match self.problems.is_empty() {
            true => None,
            false => Some(self.problems.join(" · ")),
        }
    }
}

impl From<Vec<String>> for Health {
    fn from(problems: Vec<String>) -> Health {
        Health { problems }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_found_is_nothing_said() {
        let health = Health::default();
        assert!(health.ok());
        assert_eq!(health.said(), None);
    }

    #[test]
    fn what_was_found_is_said_in_the_order_it_was_found() {
        let health = Health::from(vec!["the root can't be read".into(), "the store can't be read".into()]);
        assert!(!health.ok());
        assert_eq!(health.said().as_deref(), Some("the root can't be read · the store can't be read"));
    }
}
