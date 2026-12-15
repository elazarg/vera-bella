//! A receiving office's dated reports. An older reading can arrive later.
pub(crate) fn file_newer<T, S: Ord>(
    slot: &mut Option<T>,
    entry: T,
    observed: impl Fn(&T) -> S,
) -> bool {
    if slot
        .as_ref()
        .is_some_and(|prev| observed(prev) >= observed(&entry))
    {
        return false;
    }
    *slot = Some(entry);
    true
}
