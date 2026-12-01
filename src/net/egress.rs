use crate::net::proxy::Proxy;

pub fn pick(list: &[Proxy], index: usize) -> Option<&Proxy> {
    if list.is_empty() {
        return None;
    }
    list.get(index % list.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_list_has_no_proxy() {
        assert!(pick(&[], 0).is_none());
    }

    #[test]
    fn rotation_wraps_around() {
        let list = vec![
            Proxy {
                url: String::from("a"),
                country: String::from("us"),
            },
            Proxy {
                url: String::from("b"),
                country: String::from("de"),
            },
        ];
        assert_eq!(pick(&list, 2).unwrap().url, "a");
    }
}
