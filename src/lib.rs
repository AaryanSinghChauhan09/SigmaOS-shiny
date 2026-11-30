//! SigmaOS shiny — Shiny interactive web app runtime
#![forbid(unsafe_code)]

/// Runtime capability model for the shiny component.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShinyRuntime {
    /// Primary interpreter/launcher present.
    pub runtime_present: bool,
    /// Detected language bindings/modules.
    pub bindings: Vec<String>,
}

impl ShinyRuntime {
    /// Whether the runtime is usable.
    pub fn is_usable(&self) -> bool {
        self.runtime_present && !self.bindings.is_empty()
    }

    /// Environment exports for SigmaOS sessions.
    pub fn env_exports(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        out.push(("SHINY_HOST".to_string(), "127.0.0.1".to_string()));
        out.push(("SHINY_PORT".to_string(), "3838".to_string()));
        out
    }

    /// Render exports as KEY=VALUE lines.
    pub fn render_env(&self) -> String {
        self.env_exports()
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usable_requires_runtime_and_binding_aaa() {
        // Arrange
        let ok = ShinyRuntime {
            runtime_present: true,
            bindings: vec!["x".into()],
        };
        let no_rt = ShinyRuntime {
            runtime_present: false,
            bindings: vec!["x".into()],
        };
        // Act & Assert
        assert!(ok.is_usable());
        assert!(!no_rt.is_usable());
    }

    #[test]
    fn test_no_bindings_not_usable_aaa() {
        // Arrange
        let rt = ShinyRuntime {
            runtime_present: true,
            bindings: vec![],
        };
        // Act & Assert
        assert!(!rt.is_usable());
    }

    #[test]
    fn test_render_env_format_aaa() {
        // Arrange
        let rt = ShinyRuntime::default();
        // Act
        let out = rt.render_env();
        // Assert
        for line in out.lines() {
            assert!(line.contains('='));
        }
    }

    #[test]
    fn test_env_exports_nonempty_aaa() {
        // Arrange
        let rt = ShinyRuntime::default();
        // Act
        let env = rt.env_exports();
        // Assert
        assert!(!env.is_empty());
    }

    #[test]
    fn test_env_exports_contains_shiny_host_aaa() {
        // Arrange
        let rt = ShinyRuntime::default();
        // Act
        let env = rt.env_exports();
        // Assert
        assert!(env.iter().any(|(k, _)| k == "SHINY_HOST"));
    }

    #[test]
    fn test_render_env_line_count_matches_exports_aaa() {
        // Arrange
        let rt = ShinyRuntime::default();
        // Act
        let out = rt.render_env();
        // Assert
        assert_eq!(out.lines().count(), rt.env_exports().len());
        assert!(out.contains("SHINY_HOST=127.0.0.1"));
    }

    #[test]
    fn test_default_runtime_not_usable_aaa() {
        // Arrange
        let rt = ShinyRuntime::default();
        // Act / Assert
        assert!(!rt.is_usable());
    }

    #[test]
    fn test_runtime_clone_equality_and_usable_aaa() {
        // Arrange
        let a = ShinyRuntime {
            runtime_present: true,
            bindings: vec!["binding".into()],
        };
        // Act
        let b = a.clone();
        // Assert
        assert_eq!(a, b);
        assert!(a.is_usable());
    }
}
