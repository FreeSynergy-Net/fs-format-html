# fs-format-html

The html notation of the one command: the closed element `<fs-object target="fs:..." mode="render|act" label="...">fallback</fs-object>`. Attributes are a closed set (`target`, `mode`, `label`); any other attribute, a child or nested element, a non-`fs:` scheme in `target` and an unknown `mode` are refused as `html-fs-object-syntax`. A hand parser, no general HTML parser: the element is small and closed on purpose. The format checks syntax only; acting happens only on a person's click after a confirm, never here.

Developed with AI participation (Claude Code, Anthropic).
