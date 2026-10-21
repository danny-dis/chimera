"""Independent GNU objdump oracle for the authored, never-launched native fixture."""
import re
from verify_ree_artifact import require

SOURCE = '''__declspec(dllexport) __attribute__((noinline)) int ghost_scale(int x) {
    return x * 3 + 7;
}
__declspec(dllexport) __attribute__((noinline)) int ghost_score(int x) {
    int value = ghost_scale(x);
    return value > 20 ? value - 5 : value + 11;
}
'''
NAMES = ('ghost_scale', 'ghost_score')

# Mnemonic identities only, not operand/width equivalence. GNU's documented
# q suffix: https://sourceware.org/binutils/docs/as/i386_002dMnemonics.html
# Intel opcode aliases: https://www.felixcloutier.com/x86/sal:sar:shl:shr
# and https://www.felixcloutier.com/x86/jcc . No generic suffix stripping.
MNEMONIC_ALIASES = {
    'retq': 'ret', 'callq': 'call', 'sal': 'shl',
    'jnbe': 'ja', 'jnb': 'jae', 'jnc': 'jae',
    'jnae': 'jb', 'jc': 'jb', 'jna': 'jbe',
    'jz': 'je', 'jnz': 'jne', 'jnle': 'jg', 'jnl': 'jge',
    'jnge': 'jl', 'jng': 'jle', 'jpe': 'jp', 'jpo': 'jnp',
}


def normalized_mnemonic(mnemonic):
    name = mnemonic.lower()
    return MNEMONIC_ALIASES.get(name, name)


def oracle(disassembly):
    functions = {}
    current = None
    for line in disassembly.splitlines():
        header = re.fullmatch(r'([0-9a-fA-F]+) <([^>]+)>:', line.strip())
        if header:
            current = header[2] if header[2] in NAMES else None
            if current:
                require(current not in functions, 'duplicate fixture function')
                functions[current] = {'address': int(header[1], 16), 'instructions': []}
            continue
        instruction = re.match(r'^\s+([0-9a-fA-F]+):\s+((?:[0-9a-fA-F]{2}\s+)+)\s*(\S.*)$', line)
        if current and instruction:
            entry = {'address': int(instruction[1], 16), 'bytes': bytes.fromhex(instruction[2]).hex(),
                     'text': instruction[3].strip()}
            functions[current]['instructions'].append(entry)
            if re.match(r'ret[qwl]?\b', entry['text']):
                current = None
    require(set(functions) == set(NAMES), 'authored symbols missing from GNU oracle')
    for function in functions.values():
        instructions = function['instructions']
        require(instructions and instructions[0]['address'] == function['address'], 'oracle instructions missing')
        require(instructions[-1]['text'].startswith('ret'), 'oracle body has no final return')
        for previous, following in zip(instructions, instructions[1:]):
            require(previous['address'] + len(bytes.fromhex(previous['bytes'])) == following['address'],
                    'oracle fixture instructions are not contiguous')
    calls = [entry for entry in functions['ghost_score']['instructions'] if entry['text'].startswith('call')]
    require(len(calls) == 1, 'authored call site missing or ambiguous')
    target = re.search(r'\bcall\w*\s+([0-9a-fA-F]+)\b', calls[0]['text'])
    require(target is not None and int(target[1], 16) == functions['ghost_scale']['address'],
            'GNU oracle does not call authored scale function')
    functions['ghost_score']['call_address'] = calls[0]['address']
    return functions


def validate_result(result, operation, selector, facts):
    expected = facts[selector]
    procedure = result['procedure']
    require(procedure['name'] == selector and int(procedure['address'], 16) == expected['address'],
            'provider procedure disagrees with GNU symbol identity')
    listing = result['assembly' if operation == 'function' else 'instructions']
    actual = []
    rendered = []
    for line in listing:
        # ReaGhidraBridge.java renderAssemblyLines emits an address, mnemonic,
        # then default operand representations; do not rewrite the raw listing.
        match = re.fullmatch(r'0x([0-9a-f]+):\s+([A-Za-z][A-Za-z0-9_]*)(?:\s+(.*))?', line)
        require(match is not None, 'unexpected Ghidra instruction rendering')
        actual.append(int(match[1], 16))
        rendered.append((normalized_mnemonic(match[2]), (match[3] or '').strip()))
    require(actual == [row['address'] for row in expected['instructions']],
            'Ghidra instruction addresses differ from independent GNU body')
    checked_calls = 0
    for (mnemonic, operands), row in zip(rendered, expected['instructions']):
        gnu_mnemonic = normalized_mnemonic(row['text'].split()[0])
        require(mnemonic == gnu_mnemonic,
                'Ghidra mnemonic differs from independent GNU instruction identity')
        if gnu_mnemonic == 'call':
            target = re.fullmatch(r'callq?\s+(?:0x)?([0-9a-f]+)(?:\s+<[^>]+>)?',
                                  row['text'], re.IGNORECASE)
            require(target is not None, 'GNU fixture call is not a direct numeric target')
            actual_target = re.fullmatch(r'(?:0x)?([0-9a-f]+)', operands, re.IGNORECASE)
            require(actual_target is not None and int(actual_target[1], 16) == int(target[1], 16),
                    'Ghidra direct CALL operand differs from independent GNU target')
            checked_calls += 1
    body = procedure['body']
    size = sum(len(bytes.fromhex(row['bytes'])) for row in expected['instructions'])
    require(body['available'] is True and body['total_bytes'] == size and body['span_bytes'] == size,
            'body bytes differ from independent GNU oracle')
    require(body['ranges'] == [{'start': hex(expected['address']), 'end': hex(expected['address'] + size - 1)}],
            'body range differs from independent GNU bytes')
    if operation == 'function':
        require(isinstance(result['pseudocode'], str) and result['pseudocode'].strip(), 'no decompiler output')
        require(any(int(item['address'], 16) == facts['ghost_scale']['address'] for item in result['callees']),
                'authored direct callee absent')
        edges = [edge for edge in result['outgoing_references'] if edge['kind'].get('call') is True]
        require(any(int(edge['source_address'], 16) == expected['call_address']
                    and int(edge['target_address'], 16) == facts['ghost_scale']['address'] for edge in edges),
                'typed direct call does not agree with GNU oracle')
        require(len(result['basic_blocks']) >= 3, 'authored branch not represented')
    return {'procedure': selector, 'address': hex(expected['address']), 'instruction_count': len(actual),
            'body_bytes': size, 'independent_oracle': 'GNU objdump, not target execution',
            'verification_scope': {'instruction_addresses': True, 'normalized_mnemonics': True,
                                   'direct_call_targets': checked_calls, 'other_operands': 'not compared',
                                   'body': 'range and byte counts only', 'execution': 'not performed'}}
