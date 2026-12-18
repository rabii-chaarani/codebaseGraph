"""Run with the Python MCP SDK installed: python sdk_client.py BINARY REPO_ROOT."""
import asyncio
import sys

from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client

from contract import CALLS


async def smoke(binary, root):
    params = StdioServerParameters(
        command=binary,
        args=["mcp", "start", "--repo-root", root, "--refresh-policy", "off"],
    )
    async with stdio_client(params) as streams, ClientSession(*streams) as client:
        info = await client.initialize()
        print(info.protocolVersion, info.serverInfo)
        tools = await client.list_tools()
        assert {tool.name for tool in tools.tools} == set(CALLS)
        for name, args in CALLS.items():
            result = await client.call_tool(
                name, dict(args, output_format="json", include_structured_content=True)
            )
            assert not result.isError and result.structuredContent, result
            print(name, "ok")
        result = await client.call_tool("graph_query", {"statement": "MATCH (n) DELETE n"})
        assert result.isError
        await client.send_ping()
        print("Read-only rejection and ping OK")


if __name__ == "__main__":
    asyncio.run(smoke(*sys.argv[1:]))
