#[cfg(test)]
mod tests {
    use arena_core::paths::ArenaPaths;

    #[test]
    fn test_paths_detect() {
        let paths = ArenaPaths::detect();
        assert!(!paths.raiz.as_os_str().is_empty());
    }

    #[test]
    fn test_garantir_pastas() {
        let paths = ArenaPaths::detect();
        let result = paths.garantir_pastas();
        assert!(result.is_ok());
    }
}