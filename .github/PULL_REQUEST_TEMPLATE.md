## Summary

<!-- Briefly describe what this pull request changes and why. -->

## Checklist

- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo test --workspace` passes with zero warnings
- [ ] `.\target\release\desk-mate.exe --self-test` passes
- [ ] No network crates added (`cargo tree` audit stays clean)
- [ ] `unsafe` code remains strictly isolated in `desk-mate-platform`
- [ ] Any new UI strings are added to `TextKey` for both `Locale::Ko` and `Locale::En` with plain labels and tooltips
- [ ] Documentation updated if user-facing behavior changed
