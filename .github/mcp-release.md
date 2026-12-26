First MCP server for ScreenCraft: AI assistants take captures, search the library and annotate images. Download `screencraft-mcp.exe`, put it into a folder and add it once.

The server works with every AI program that supports MCP over stdio. Most take this entry in their MCP configuration:

```json
{"mcpServers": {"screencraft": {"command": "C:\\Tools\\screencraft-mcp.exe"}}}
```

| Program | Where to add it |
|---|---|
| Claude Desktop | Settings, Developer, Edit Config |
| Gemini CLI | `%USERPROFILE%\.gemini\settings.json` |
| GitHub Copilot | `%USERPROFILE%\.copilot\mcp-config.json`, the entry also needs `"type": "stdio", "tools": ["*"]` |
| ChatGPT, Codex | `codex mcp add screencraft -- "C:\Tools\screencraft-mcp.exe"` |
| Claude Code | `claude mcp add --scope user screencraft -- "C:\Tools\screencraft-mcp.exe"` |

Other programs: add an MCP server of type "stdio" with the same command.

Details: README, section "AI assistants (MCP)".
