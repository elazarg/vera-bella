//! Share fixed-size map layers across scenarios and personal views. A
//! builder writing to a cloned terrain detaches only the layer it edits.
use std::ops::{Deref, DerefMut};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub struct Raster<T>(Arc<[T]>);

impl<T> From<Vec<T>> for Raster<T> {
    fn from(data: Vec<T>) -> Self { Self(data.into()) }
}

impl<T> Deref for Raster<T> {
    type Target = [T];
    fn deref(&self) -> &[T] { &self.0 }
}

impl<T: Clone> DerefMut for Raster<T> {
    fn deref_mut(&mut self) -> &mut [T] { Arc::make_mut(&mut self.0) }
}

impl<'a, T> IntoIterator for &'a Raster<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter { self.iter() }
}

#[cfg(test)]
mod tests {
    use crate::terrain::{Going, Terrain};

    #[test]
    fn writing_to_a_copy_detaches_only_the_edited_layer() {
        let mut a = Terrain::flat(10.0, 10.0, 1.0);
        a.set_going(0, Going::OPEN);
        let mut b = a.clone();
        assert_eq!(a.height_m.as_ptr(), b.height_m.as_ptr());
        assert_eq!(a.going.as_ptr(), b.going.as_ptr());
        b.height_m[0] = 3.0;
        assert_eq!(a.height_m[0], 0.0);
        assert_ne!(a.height_m.as_ptr(), b.height_m.as_ptr());
        assert_eq!(a.going.as_ptr(), b.going.as_ptr());
        b.going[0] = 0;
        assert_ne!(a.going[0], b.going[0]);
        assert_eq!(a.veg_height_m.as_ptr(), b.veg_height_m.as_ptr());
    }
}
