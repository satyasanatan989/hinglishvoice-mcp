@echo off
setlocal
if not exist "%~dp0hinglishvoice-mcp.exe" goto missing
where.exe codex >nul 2>nul
if errorlevel 1 goto manual
echo Adding HinglishVoice as a local MCP server in your Codex CLI configuration.
echo Server: "%~dp0hinglishvoice-mcp.exe"
choice /C YN /M "Connect to Codex"
if errorlevel 2 exit /b
call codex mcp add hinglishvoice -- "%~dp0hinglishvoice-mcp.exe"
if errorlevel 1 goto manual
echo Connected. Restart the Codex session to discover the six tools.
pause
exit /b
:manual
echo Use the following configuration in a client supporting mcpServers JSON:
"%~dp0hinglishvoice-mcp.exe" config
echo For Codex config.toml see MCP.md instead.
pause
exit /b
:missing
echo Extract the full Windows package before running this helper.
pause
