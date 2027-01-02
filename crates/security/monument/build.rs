fn main() {
    adler_build::Build::new()
        .interface("main", "app/main.tsx")
        .interface("greeter", "app/greeter.tsx")
        .run();
}
