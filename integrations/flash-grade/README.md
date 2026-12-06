# Flash Agent-Safety Grader

Run a zero-dependency OWASP Agentic Top 10 readiness audit on any local repository and generate an embeddable README SVG badge.

## Usage

```bash
node integrations/flash-grade/bin/flash-grade.mjs . --badge docs/flash-grade.svg
```

Embed the generated badge in your `README.md`:

```markdown
![Flash Agent-Safe](docs/flash-grade.svg)
```
