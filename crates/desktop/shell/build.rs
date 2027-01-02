fn main() {
    adler_build::Build::new()
        .interface("main", "app/main.tsx")
        .run();
}
