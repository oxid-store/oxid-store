//! CPF and CNPJ (the Brazilian tax numbers a payment gateway asks for), checked by their digits.

/// The digits of a valid CPF or CNPJ, or `None`.
pub fn normalize(raw: &str) -> Option<String> {
    let digits: Vec<u32> = raw.chars().filter_map(|c| c.to_digit(10)).collect();
    let valid = match digits.len() {
        11 => cpf_ok(&digits),
        14 => cnpj_ok(&digits),
        _ => false,
    };
    valid.then(|| digits.iter().map(|d| char::from_digit(*d, 10).unwrap_or('0')).collect())
}

fn all_equal(d: &[u32]) -> bool {
    d.iter().all(|x| *x == d[0])
}

fn cpf_ok(d: &[u32]) -> bool {
    if all_equal(d) {
        return false;
    }
    let check = |len: usize| {
        let sum: u32 = d[..len].iter().enumerate().map(|(i, x)| x * (len as u32 + 1 - i as u32)).sum();
        let rest = (sum * 10) % 11;
        if rest == 10 { 0 } else { rest }
    };
    check(9) == d[9] && check(10) == d[10]
}

fn cnpj_ok(d: &[u32]) -> bool {
    if all_equal(d) {
        return false;
    }
    const W1: [u32; 12] = [5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    const W2: [u32; 13] = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let digit = |weights: &[u32]| {
        let sum: u32 = weights.iter().zip(d).map(|(w, x)| w * x).sum();
        let rest = sum % 11;
        if rest < 2 { 0 } else { 11 - rest }
    };
    digit(&W1) == d[12] && digit(&W2) == d[13]
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn checks_the_digits_and_strips_the_mask() {
        assert_eq!(normalize("529.982.247-25").as_deref(), Some("52998224725"));
        assert_eq!(normalize("11.222.333/0001-81").as_deref(), Some("11222333000181"));
        assert!(normalize("529.982.247-24").is_none());
        assert!(normalize("111.111.111-11").is_none());
        assert!(normalize("11.222.333/0001-80").is_none());
        assert!(normalize("123").is_none());
        assert!(normalize("").is_none());
    }
}
