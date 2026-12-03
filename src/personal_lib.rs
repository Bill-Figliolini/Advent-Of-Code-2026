use std::{collections::HashMap, hash::Hash};

pub struct Counter<T>
where
    T: PartialEq + Eq + Hash,
{
    inner: HashMap<T, usize>,
}

impl<T> Counter<T>
where
    T: PartialEq + Eq + Hash + Copy,
{
    pub fn take(&mut self, k: &T) -> Option<(T, usize)> {
        self.inner.remove_entry(k)
    }
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
    pub fn keys(&self) -> Vec<T> {
        self.inner.keys().copied().collect()
    }
}
impl<T> FromIterator<T> for Counter<T>
where
    T: PartialEq + Eq + Hash,
{
    fn from_iter<I>(input: I) -> Self
    where
        I: IntoIterator<Item = T>,
    {
        let inner = input.into_iter().fold(HashMap::new(), |mut acc, input| {
            *acc.entry(input).or_insert(0) += 1;
            acc
        });
        Counter { inner }
    }
}
impl<T> IntoIterator for Counter<T>
where
    T: PartialEq + Eq + Hash,
{
    type Item = (T, usize);

    type IntoIter = std::collections::hash_map::IntoIter<T, usize>;

    fn into_iter(self) -> Self::IntoIter {
        self.inner.into_iter()
    }
}
