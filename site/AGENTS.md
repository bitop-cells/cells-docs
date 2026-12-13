# Public guides

Work from this directory with Node.js 22. Run ./check after changes. It installs locked packages and verifies the static export. The site must build without private dependencies.

- Keep public MDX under content/docs. Include new pages in meta.json and link them from an existing guide.
- Check the actual MCP tool inputs, controller validation and portal labels before documenting behaviors. Label sample results and keep deployment details, credentials and personal data out of all public content.
- Use lib/site.ts for external destinations. Keep fonts, screenshots and search local.
- For layout changes, verify phone and desktop widths, keyboard focus and both themes.
- Publishing and deployment are separate from local verification.
