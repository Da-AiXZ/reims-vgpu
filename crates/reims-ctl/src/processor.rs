//! Apple SMBIOS processor types for the host CPU family shown in an x86-64 macOS guest.

/// Returns the OpenCore ProcessorType for this host's CPU family and the guest's vCPU count.
#[cfg(target_arch = "x86_64")]
pub fn for_host(cpus: u32) -> Option<u16> {
    use std::arch::x86_64::__cpuid;

    if __cpuid(0x8000_0000).eax < 0x8000_0004 {
        return None;
    }

    let bytes: Vec<u8> = (0x8000_0002..=0x8000_0004)
        .flat_map(|leaf| {
            let registers = __cpuid(leaf);
            [registers.eax, registers.ebx, registers.ecx, registers.edx]
                .into_iter()
                .flat_map(u32::to_le_bytes)
        })
        .collect();
    let brand = String::from_utf8_lossy(&bytes);
    for_brand(
        brand.trim_matches(|c: char| c == '\0' || c.is_whitespace()),
        cpus,
    )
}

/// Other host architectures do not expose an x86 CPU brand.
#[cfg(not(target_arch = "x86_64"))]
pub fn for_host(_cpus: u32) -> Option<u16> {
    None
}

#[cfg(any(target_arch = "x86_64", test))]
fn for_brand(brand: &str, cpus: u32) -> Option<u16> {
    let normalized = brand
        .to_ascii_lowercase()
        .replace("(r)", " ")
        .replace("(tm)", " ");
    let words: Vec<_> = normalized
        .split(|c: char| c.is_whitespace() || c == '-')
        .filter(|word| !word.is_empty())
        .collect();
    if words
        .iter()
        .any(|word| matches!(*word, "xeon" | "threadripper" | "epyc"))
    {
        // macOS counts 5–8 vCPUs as eight cores, which has a name in the Xeon W family.
        return match cpus {
            1..=4 => Some(0x0501),
            5..=16 => Some(0x0F01),
            _ => None,
        };
    }

    // Apple's name table is keyed by family and the core count reported by the guest.
    // Keep automatic detection where this family has no label for the VM's topology.
    let processor_type = |rank: &str| match (rank, cpus) {
        ("3", 2..=4) => Some(0x0909),
        ("5", 2..=8) => Some(0x0609),
        ("7", 2..=8) => Some(0x0709),
        ("9", 5..=8) => Some(0x1009),
        _ => None,
    };
    if let Some(value) = words
        .iter()
        .find_map(|word| word.strip_prefix('i').and_then(processor_type))
    {
        return Some(value);
    }

    // Intel Core and AMD Ryzen ranks share Apple's corresponding display families.
    words.iter().enumerate().find_map(|(index, word)| {
        let qualifiers: &[&str] = match *word {
            "core" => &["ultra"],
            "ryzen" => &["ai", "pro"],
            _ => return None,
        };
        let rank = words[index + 1..]
            .iter()
            .find(|word| !qualifiers.contains(word))?;
        processor_type(rank)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_brand_maps_to_an_apple_processor_type() {
        for (brand, cpus, expected) in [
            ("Intel(R) Core(TM) i7 CPU         920  @ 2.67GHz", 4, 0x0709),
            ("Intel(R) Core(TM) i3-8100B CPU @ 3.60GHz", 4, 0x0909),
            ("Intel(R) Core(TM) i5-1035G1 CPU @ 1.00GHz", 4, 0x0609),
            ("12th Gen Intel(R) Core(TM) i5-12400", 8, 0x0609),
            ("12th Gen Intel(R) Core(TM) i7-12700H", 8, 0x0709),
            ("13th Gen Intel(R) Core(TM) i9-13900H", 8, 0x1009),
            ("Intel(R) Core(TM) Ultra 5 125H", 6, 0x0609),
            ("Intel(R) Core(TM) Ultra 7 155H", 8, 0x0709),
            ("Intel(R) Core(TM) Ultra 9 275HX", 8, 0x1009),
            ("Intel(R) Core(TM) 3 100U", 4, 0x0909),
            ("Intel(R) Core(TM) 7 150U", 8, 0x0709),
            ("Intel(R) Xeon(R) W-2145 CPU @ 3.70GHz", 4, 0x0501),
            ("Intel(R) Xeon(R) W-2145 CPU @ 3.70GHz", 5, 0x0F01),
            ("Intel(R) Xeon(R) CPU E5-2680 v4 @ 2.40GHz", 6, 0x0F01),
            ("Intel(R) Xeon(R) Gold 6338 CPU @ 2.00GHz", 8, 0x0F01),
            ("AMD Ryzen 3 3200G with Radeon Vega Graphics", 4, 0x0909),
            ("AMD Ryzen 5 5600X 6-Core Processor", 6, 0x0609),
            ("AMD Ryzen 5 PRO 4650G with Radeon Graphics", 8, 0x0609),
            ("AMD Ryzen 7 7840HS w/ Radeon 780M Graphics", 4, 0x0709),
            ("AMD Ryzen 7 7840HS w/ Radeon 780M Graphics", 8, 0x0709),
            ("AMD Ryzen 7 8745H w/ Radeon 780M Graphics", 8, 0x0709),
            ("AMD Ryzen 9 7950X 16-Core Processor", 8, 0x1009),
            ("AMD Ryzen AI 9 HX 370 w/ Radeon 890M Graphics", 8, 0x1009),
            ("AMD Ryzen AI 7 PRO 360 w/ Radeon 880M Graphics", 8, 0x0709),
            ("AMD Ryzen Threadripper PRO 5995WX 64-Cores", 1, 0x0501),
            ("AMD EPYC 7763 64-Core Processor", 8, 0x0F01),
        ] {
            assert_eq!(for_brand(brand, cpus), Some(expected), "{brand}");
        }
    }

    #[test]
    fn a_family_without_a_label_for_the_core_count_keeps_automatic_detection() {
        for (brand, cpus) in [
            ("Intel Core i3-8100B", 8),
            ("Intel Core i5-12400", 1),
            ("Intel Core i7-12700", 10),
            ("Intel Core i9-13900H", 4),
            ("Intel Xeon E5-2680", 17),
        ] {
            assert_eq!(for_brand(brand, cpus), None, "{brand}");
        }
    }

    #[test]
    fn an_unrecognized_host_leaves_processor_type_to_opencore() {
        for brand in [
            "Intel(R) Core(TM)2 Duo CPU     E8400  @ 3.00GHz",
            "Intel(R) Core(TM) m3-7Y30 CPU @ 1.00GHz",
            "Intel(R) Pentium(R) Gold 7505 @ 2.00GHz",
            "Intel(R) Celeron(R) N4020 CPU @ 1.10GHz",
            "Intel(R) N100",
            "AMD Athlon Silver 3050U with Radeon Graphics",
            "AMD Ryzen AI Max+ 395 w/ Radeon 8060S",
            "AMD Ryzen Z1 Extreme",
            "Intel Core Processor (Skylake, IBRS, no TSX)",
            "",
        ] {
            assert_eq!(for_brand(brand, 8), None, "{brand}");
        }
    }
}
