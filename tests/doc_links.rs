//! Repository test split from `doc_examples.rs`: links resolve against the whole repository, not the package.

/// Given README and all guides, when checking their links, then each resolves inside the repo.
#[test]
fn readme_and_guide_links_resolve() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize()?;
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page)?;
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().ok_or("link target")?;
            let is_readme =
                page.ends_with("README.md") || page.ends_with("numbers-with-an-uncertainty.md");
            let stripped = target
                .strip_prefix("https://github.com/ricemath/ricemath-chem-props/blob/main/")
                .filter(|_| is_readme);
            let absolute = stripped.is_some() && !page.ends_with("README.md");
            let target = stripped.unwrap_or(target);
            if is_readme && target.starts_with("https://") {
                continue;
            }
            let path = target.split('#').next().ok_or("link path")?;
            assert!(!path.contains(':'), "external link in {}", page.display());
            let base = if absolute {
                root.clone()
            } else {
                page.parent().ok_or("page parent")?.to_path_buf()
            };
            let resolved = base.join(path);
            assert!(
                resolved.exists(),
                "broken link {target} in {}",
                page.display()
            );
            assert!(resolved.canonicalize()?.starts_with(&root));
        }
    }
    Ok(())
}
