import { readFileSync, writeFileSync } from 'node:fs';
import { OpenAICompatibleProvider } from '../packages/chimera-providers/dist/index.js';

const model = 'meituan/longcat-2.5-preview:free';
const fixture = new URL('./longcat-provider-fixture.txt', import.meta.url);
writeFileSync(fixture, 'NOUS_LONGCAT_TOOL_ROUNDTRIP_READY');
const provider = new OpenAICompatibleProvider({ baseUrl: 'http://127.0.0.1:8647', apiKey: 'local-placeholder', model, options: { timeoutMs: 90000 } });
const messages = [{ role: 'user', content: 'Call read_readiness_file, then repeat its exact contents. This is only a provider plumbing probe.' }];
const tools = [{ name: 'read_readiness_file', description: 'Read the actual local readiness fixture.', parameters: { type: 'object', properties: {}, additionalProperties: false } }];
const first = await provider.complete(messages, { maxTokens: 512, temperature: 0, tools, toolChoice: 'required' });
const call = first.toolCalls?.[0];
if (!call || call.name !== 'read_readiness_file') throw new Error('Provider emitted no expected tool call');
messages.push({ role: 'assistant', content: first.content, toolCalls: first.toolCalls });
messages.push({ role: 'tool', content: readFileSync(fixture, 'utf8'), toolResultId: call.id, toolName: call.name });
const second = await provider.complete(messages, { maxTokens: 512, temperature: 0 });
const result = { kind: 'provider-readiness-only', model, tool: call.name, reply: second.content, firstUsage: first.usage, secondUsage: second.usage, passed: second.content.includes('NOUS_LONGCAT_TOOL_ROUNDTRIP_READY') };
writeFileSync(new URL('./longcat-provider-roundtrip.json', import.meta.url), JSON.stringify(result, null, 2));
console.log(JSON.stringify(result));
if (!result.passed) process.exitCode = 1;
