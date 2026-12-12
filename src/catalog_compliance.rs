use super::*;

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_ferris() {
    let snapshot = CRABS[0];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("ferris", 2, 0, 8.0, 102.0, 139.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_html5() {
    let snapshot = CRABS[1];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("html5", 2, 0, 6.0, 88.0, 145.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_css3() {
    let snapshot = CRABS[2];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("css3", 3, 0, 6.0, 73.0, 136.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_javascript() {
    let snapshot = CRABS[3];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("javascript", 3, 0, 6.0, 85.0, 133.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_php() {
    let snapshot = CRABS[4];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("php", 4, 0, 6.0, 96.0, 133.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_bash() {
    let snapshot = CRABS[5];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("bash", 4, 0, 6.0, 82.0, 144.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_perl() {
    let snapshot = CRABS[6];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("perl", 5, 0, 6.0, 77.0, 135.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_go() {
    let snapshot = CRABS[7];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("go", 6, 1, 2.2, 115.0, 163.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_typescript() {
    let snapshot = CRABS[8];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("typescript", 7, 1, 2.2, 94.0, 152.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_android() {
    let snapshot = CRABS[9];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("android", 8, 1, 2.2, 101.0, 166.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_nodejs() {
    let snapshot = CRABS[10];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("nodejs", 8, 1, 2.2, 123.0, 164.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_c() {
    let snapshot = CRABS[11];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("c", 8, 1, 2.2, 110.0, 164.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_git() {
    let snapshot = CRABS[12];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("git", 9, 1, 2.2, 91.0, 158.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_sqlite() {
    let snapshot = CRABS[13];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("sqlite", 9, 1, 2.2, 71.0, 158.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_dart() {
    let snapshot = CRABS[14];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("dart", 9, 1, 2.2, 88.0, 164.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_python() {
    let snapshot = CRABS[15];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("python", 10, 1, 2.2, 117.0, 150.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_mysql() {
    let snapshot = CRABS[16];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("mysql", 10, 1, 2.2, 99.0, 155.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_nginx() {
    let snapshot = CRABS[17];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("nginx", 10, 1, 2.2, 94.0, 158.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_ruby() {
    let snapshot = CRABS[18];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("ruby", 11, 1, 2.2, 110.0, 162.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_ubuntu() {
    let snapshot = CRABS[19];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("ubuntu", 11, 1, 2.2, 120.0, 161.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_java() {
    let snapshot = CRABS[20];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("java", 12, 1, 2.2, 69.0, 166.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_debian() {
    let snapshot = CRABS[21];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("debian", 12, 1, 2.2, 115.0, 153.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_linux() {
    let snapshot = CRABS[22];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("linux", 18, 2, 0.7, 112.0, 185.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_cplusplus() {
    let snapshot = CRABS[23];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("cplusplus", 20, 2, 0.7, 86.0, 184.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_csharp() {
    let snapshot = CRABS[24];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("csharp", 22, 2, 0.7, 88.0, 179.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_redis() {
    let snapshot = CRABS[25];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("redis", 22, 2, 0.7, 132.0, 178.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_swift() {
    let snapshot = CRABS[26];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("swift", 24, 2, 0.7, 105.0, 174.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_mongodb() {
    let snapshot = CRABS[27];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("mongodb", 24, 2, 0.7, 97.0, 180.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_docker() {
    let snapshot = CRABS[28];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("docker", 25, 2, 0.7, 83.0, 182.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_kotlin() {
    let snapshot = CRABS[29];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("kotlin", 26, 2, 0.7, 78.0, 184.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_angular() {
    let snapshot = CRABS[30];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("angular", 27, 2, 0.7, 89.0, 182.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_react() {
    let snapshot = CRABS[31];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("react", 28, 2, 0.7, 80.0, 189.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_svelte() {
    let snapshot = CRABS[32];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("svelte", 29, 2, 0.7, 101.0, 187.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_github() {
    let snapshot = CRABS[33];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("github", 30, 2, 0.7, 82.0, 175.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_scala() {
    let snapshot = CRABS[34];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("scala", 31, 2, 0.7, 86.0, 187.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_vuejs() {
    let snapshot = CRABS[35];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("vuejs", 32, 2, 0.7, 87.0, 190.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_elixir() {
    let snapshot = CRABS[36];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("elixir", 33, 2, 0.7, 82.0, 182.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_bun() {
    let snapshot = CRABS[37];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("bun", 34, 2, 0.7, 119.0, 185.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_postgresql() {
    let snapshot = CRABS[38];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("postgresql", 35, 2, 0.7, 98.0, 177.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_godot() {
    let snapshot = CRABS[39];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("godot", 36, 2, 0.7, 116.0, 186.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_kubernetes() {
    let snapshot = CRABS[40];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("kubernetes", 38, 2, 0.7, 79.0, 174.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_cloudflare() {
    let snapshot = CRABS[41];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("cloudflare", 40, 2, 0.7, 124.0, 187.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_lua() {
    let snapshot = CRABS[42];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("lua", 50, 3, 0.5, 151.0, 198.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_bsod() {
    let snapshot = CRABS[43];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("bsod", 60, 3, 0.5, 132.0, 204.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_zig() {
    let snapshot = CRABS[44];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("zig", 65, 3, 0.5, 159.0, 207.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_haskell() {
    let snapshot = CRABS[45];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("haskell", 70, 3, 0.5, 154.0, 199.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_wasm() {
    let snapshot = CRABS[46];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("wasm", 75, 3, 0.5, 145.0, 196.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_e404() {
    let snapshot = CRABS[47];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("e404", 80, 3, 0.5, 138.0, 199.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_vim() {
    let snapshot = CRABS[48];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("vim", 90, 3, 0.5, 126.0, 202.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_archlinux() {
    let snapshot = CRABS[49];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("archlinux", 100, 3, 0.5, 163.0, 194.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_unsafe() {
    let snapshot = CRABS[50];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("unsafe", 150, 4, 0.0, 42.0, 520.0)
    );
}

#[test]
fn validate_enterprise_crustacean_catalog_compliance_for_corro() {
    let snapshot = CRABS[51];
    assert_eq!(
        (snapshot.id, snapshot.mult, snapshot.tier, snapshot.weight, snapshot.speed, snapshot.size),
        ("corro", -5, 5, 5.0, 65.0, 135.0)
    );
}
