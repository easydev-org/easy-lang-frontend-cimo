#[test]
fn p() {
    for s in [
        "constexpr int f() { constexpr int x = 5; return x * 2; }\nint main() { print(f()); return 0; }",
        "constexpr int f() { int a[3][2] = {{1,2},{3,4},{5,6}}; return a[2][1]; }\nint main() { print(f()); return 0; }",
        "constexpr int f() { int x = 0; do { x++; } while (x < 4); return x; }\nint main() { print(f()); return 0; }",
        "template<int N> constexpr int fact() { return N <= 1 ? 1 : N * fact<N-1>(); }\nint main() { print(fact<5>()); return 0; }",
        "template<typename T> constexpr bool same = sizeof(T) == 4;\nint main() { print(same<int>()); return 0; }",
    ] {
        println!("PARSE {:?}", easy_lang_frontend_cimo::parse_ok(s).map(|_| ()).map_err(|e| e.to_string()));
    }
}
