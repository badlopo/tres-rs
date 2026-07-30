mod de;
mod ser;

#[derive(Debug, Default, PartialEq, Eq)]
pub enum Tres<T> {
    #[default]
    Absent,
    Null,
    Value(T),
}

impl<T> Tres<T> {
    pub fn is_absent(&self) -> bool {
        matches!(self, Tres::Absent)
    }
}

pub use tres_macros::tres_object;
