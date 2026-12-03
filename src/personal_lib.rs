use std::{collections::HashMap, hash::Hash};

pub struct Counter<T>
where
    T: PartialEq + Eq + Hash,
{
    inner: HashMap<T, usize>,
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
