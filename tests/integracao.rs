use ara1399::catalogo::CATALOG;
use ara1399::grafico::chart_svg;
use ara1399::nucleo::{normalize, result_json, roles, search, themes};
use ara1399::web::PAGE;

#[test]
fn catalog_has_100_without_gaps() {
    assert_eq!(CATALOG.len(), 100);
    for (i, e) in CATALOG.iter().enumerate() { assert_eq!(e.n, 1300 + i as u32); }
    assert_eq!(CATALOG[0].name, "Curador de História Local");
    assert_eq!(CATALOG[99].name, "Central Suprema Cultura");
    assert_eq!(CATALOG[99].desc, "catálogo e hub da família ARA 13xx de cultura, memória & futuro");
}
#[test]
fn theme_and_role_counts_sum_to_100() {
    let th = themes();
    assert_eq!(th.len(), 21);
    assert_eq!(th.iter().map(|t| t.1).sum::<usize>(), 100);
    assert!(th.iter().any(|t| t.0 == "Museus" && t.1 == 5));
    assert!(th.iter().any(|t| t.0 == "Memória da Internet" && t.1 == 4));
    assert!(th.iter().any(|t| t.0 == "Central / Hub" && t.1 == 1));
    let ro = roles();
    assert_eq!(ro.len(), 6);
    assert_eq!(ro.iter().map(|t| t.1).sum::<usize>(), 100);
    for (r, c) in [("Curador", 20), ("Guia", 20), ("Arquivo", 20), ("Explorador", 20), ("Ateliê", 19), ("Central Suprema", 1)] {
        assert!(ro.iter().any(|t| t.0 == r && t.1 == c), "role {r}");
    }
}
#[test]
fn search_by_term_theme_role_and_number() {
    assert_eq!(search("museus", "", "").len(), 5);
    assert_eq!(search("", "Poesia", "").len(), 5);
    assert_eq!(search("musica", "", "").len(), 5); // accent-insensitive
    assert_eq!(search("historia local", "", "").len(), 5);
    assert_eq!(search("", "", "Ateliê").len(), 19);
    assert_eq!(search("", "Folclore", "Guia").len(), 1);
    assert_eq!(search("1399", "", "").len(), 1);
    assert_eq!(search("inexistente-zzz", "", "").len(), 0);
    assert_eq!(normalize("Memória Ç"), "memoria c");
}
#[test]
fn links_are_github_repos() {
    for e in CATALOG { assert_eq!(e.url(), format!("https://github.com/allyxzs/ara{}", e.n)); }
    let j = result_json("museus", "", "");
    assert!(j.contains("\"count\":5") && j.contains("https://github.com/allyxzs/ara1310") && j.contains("\"roles\""));
}
#[test]
fn chart_is_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("Museus") && chart_svg().contains("ARA 13xx"));
}
#[test]
fn page_is_trilingual() {
    for marker in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "localStorage.getItem(\"ara1399-lang\")", "localStorage.setItem(\"ara1399-lang\""] {
        assert!(PAGE.contains(marker), "missing {marker}");
    }
    let keys = ["title", "subtitle", "search", "placeholder", "all", "all_roles", "agents", "themes", "roles", "showing", "of", "open", "catalog_note", "try_title", "tryhint", "run", "ok", "err", "limits"];
    let en = PAGE.split("\"pt\": {").next().unwrap();
    let pt = PAGE.split("\"pt\": {").nth(1).unwrap().split("\"es\": {").next().unwrap();
    let es = PAGE.split("\"es\": {").nth(1).unwrap();
    for k in keys {
        let pat = format!("\"{}\":", k);
        assert!(en.contains(&pat) && pt.contains(&pat) && es.contains(&pat), "key {k}");
    }
}
#[test]
fn readmes_exist_and_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let s = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("{f}"));
        assert!(s.contains("README.pt-BR.md") && s.contains("README.es.md") && s.contains("assets/demo.gif"), "{f}");
    }
}
