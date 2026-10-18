"""Synthetic oracle guard tests; not real Ghidra or target execution evidence."""
import copy
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2]/'scripts'))
from ree_native_fixture import oracle, validate_result

DISASSEMBLY = '''0000000180001000 <ghost_scale>:
   180001000: c3                    ret
0000000180001010 <ghost_score>:
   180001010: e8 eb ff ff ff        call   180001000 <ghost_scale>
   180001015: c3                    ret
'''


class NativeOracleChecks(unittest.TestCase):
    def setUp(self):
        self.facts = oracle(DISASSEMBLY)
        self.result = {'procedure':{'name':'ghost_score','address':'0x180001010',
            'body':{'available':True,'total_bytes':6,'span_bytes':6,
                    'ranges':[{'start':'0x180001010','end':'0x180001015'}]}},
            'assembly':['0x180001010: CALL 0x180001000','0x180001015: RET'],
            'pseudocode':'ghost_scale(x); return;',
            'callees':[{'address':'0x180001000'}],
            'outgoing_references':[{'source_address':'0x180001010','target_address':'0x180001000','kind':{'call':True}}],
            'basic_blocks':[{}, {}, {}]}

    def test_extracts_independent_symbol_instruction_and_call_facts(self):
        self.assertEqual(self.facts['ghost_scale']['address'], 0x180001000)
        self.assertEqual(self.facts['ghost_score']['call_address'], 0x180001010)
        self.assertEqual(validate_result(self.result,'function','ghost_score',self.facts)['body_bytes'],6)

    def test_missing_symbols_instructions_or_authored_call_are_refused(self):
        for text in ['', DISASSEMBLY.replace('ghost_scale>:', 'other>:'),
                     DISASSEMBLY.replace('call   180001000','call   180002000'),
                     DISASSEMBLY.replace('   180001015: c3                    ret','')]:
            with self.subTest(text=text), self.assertRaises(RuntimeError):
                oracle(text)

    def test_instruction_identity_ranges_and_counts_cannot_be_substituted(self):
        mutations = [('name','wrong'),('address','0x180002000')]
        for key,value in mutations:
            changed=copy.deepcopy(self.result)
            changed['procedure'][key]=value
            with self.subTest(key=key), self.assertRaises(RuntimeError):
                validate_result(changed,'function','ghost_score',self.facts)
        for key,value in [('total_bytes',7),('span_bytes',7),('available',False),('ranges',[])]:
            changed=copy.deepcopy(self.result)
            changed['procedure']['body'][key]=value
            with self.subTest(key=key), self.assertRaises(RuntimeError):
                validate_result(changed,'function','ghost_score',self.facts)
        changed=copy.deepcopy(self.result)
        changed['assembly'].pop()
        with self.assertRaises(RuntimeError):
            validate_result(changed,'function','ghost_score',self.facts)

    def test_wrong_callee_reference_or_empty_decompilation_is_refused(self):
        for key,value in [('callees',[]),('outgoing_references',[]),('pseudocode',''),('basic_blocks',[])]:
            changed=copy.deepcopy(self.result)
            changed[key]=value
            with self.subTest(key=key), self.assertRaises(RuntimeError):
                validate_result(changed,'function','ghost_score',self.facts)

    def test_mnemonic_mutants_are_refused_with_addresses_and_body_preserved(self):
        for operation in ('function', 'instructions'):
            for instruction in ('INVENTED_INSTRUCTION 0x180001000', 'JMP 0x180001000',
                                'CALL_INVENTED 0x180001000'):
                changed = copy.deepcopy(self.result)
                changed['assembly'][0] = '0x180001010: ' + instruction
                changed['instructions'] = changed['assembly']
                with self.subTest(operation=operation, instruction=instruction), self.assertRaises(RuntimeError):
                    validate_result(changed, operation, 'ghost_score', self.facts)

    def test_direct_call_operand_mutants_are_refused_despite_correct_edges(self):
        for operation in ('function', 'instructions'):
            for operand in ('0x180002000', 'RAX', '[0x180001000]', '0x180001000+1',
                            '0x180001000, 0x180002000', ''):
                changed = copy.deepcopy(self.result)
                changed['assembly'][0] = '0x180001010: CALL ' + operand
                changed['instructions'] = changed['assembly']
                with self.subTest(operation=operation, operand=operand), self.assertRaises(RuntimeError):
                    validate_result(changed, operation, 'ghost_score', self.facts)

    def test_documented_mnemonic_spellings_are_accepted_without_rewriting_raw_text(self):
        # GNU size suffixes and Intel's SAL/SHL and Jcc spelling aliases.
        cases = [('c3', 'retq', 'RET'), ('c3', 'ret', 'RETQ'),
                 ('d1 e0', 'shl eax,1', 'SAL EAX,0x1'),
                 ('d1 e0', 'sal eax,1', 'SHL EAX,0x1')]
        for opcode, names in [('77', ('ja', 'jnbe')), ('73', ('jae', 'jnb', 'jnc')),
                              ('72', ('jb', 'jnae', 'jc')), ('76', ('jbe', 'jna')),
                              ('74', ('je', 'jz')), ('75', ('jne', 'jnz')),
                              ('7f', ('jg', 'jnle')), ('7d', ('jge', 'jnl')),
                              ('7c', ('jl', 'jnge')), ('7e', ('jle', 'jng')),
                              ('7a', ('jp', 'jpe')), ('7b', ('jnp', 'jpo'))]:
            for name in names[1:]:
                cases.append((opcode + ' 00', names[0] + ' 180001002', name.upper() + ' 0x180001002'))
        for encoded, gnu, ghidra in cases:
            text = DISASSEMBLY.replace('   180001000: c3                    ret',
                f'   180001000: {encoded}    {gnu}\n'
                f'   {0x180001000 + len(encoded.split()):x}: c3    ret' if not gnu.startswith('ret') else
                f'   180001000: {encoded}    {gnu}')
            facts = oracle(text)
            rows = facts['ghost_scale']['instructions']
            size = sum(len(bytes.fromhex(row['bytes'])) for row in rows)
            result = {'procedure': {'name': 'ghost_scale', 'address': '0x180001000',
                'body': {'available': True, 'total_bytes': size, 'span_bytes': size,
                         'ranges': [{'start': '0x180001000', 'end': hex(0x180001000 + size - 1)}]}},
                'instructions': ['0x180001000: ' + ghidra] +
                    [hex(row['address']) + ': RET' for row in rows[1:]]}
            original = copy.deepcopy((result, facts))
            with self.subTest(gnu=gnu, ghidra=ghidra):
                validate_result(result, 'instructions', 'ghost_scale', facts)
                self.assertEqual((result, facts), original)

    def test_call_spelling_and_hex_rendering_are_accepted(self):
        facts = oracle(DISASSEMBLY.replace('call   ', 'callq   '))
        for operand in ('0x180001000', '180001000', '0x0000000180001000'):
            changed = copy.deepcopy(self.result)
            changed['assembly'][0] = '0x180001010: CALL ' + operand
            validate_result(changed, 'function', 'ghost_score', facts)

    def test_non_aliases_and_address_mutations_are_refused(self):
        for line in ('0x180001015: RET_INVENTED', '0x180001015: RETQQ',
                     '0x180001015: RETF', '0x180001015: NOP',
                     '0x180001016: RET', '0x180001015:'):
            changed = copy.deepcopy(self.result)
            changed['assembly'][1] = line
            with self.subTest(line=line), self.assertRaises(RuntimeError):
                validate_result(changed, 'function', 'ghost_score', self.facts)

    def test_verification_facts_do_not_claim_general_operand_or_execution_equivalence(self):
        actual = validate_result(self.result, 'function', 'ghost_score', self.facts)
        self.assertEqual(actual['verification_scope'], {
            'instruction_addresses': True, 'normalized_mnemonics': True,
            'direct_call_targets': 1, 'other_operands': 'not compared',
            'body': 'range and byte counts only', 'execution': 'not performed'})

    def test_different_shift_and_branch_identities_are_not_aliases(self):
        for encoded, gnu, mutants in [('d1 e0', 'shl eax,1', ('SAR EAX,1', 'SHR EAX,1')),
                                      ('7e 00', 'jle 180001002', ('JG 0x180001002', 'JL 0x180001002'))]:
            facts = oracle(DISASSEMBLY.replace('   180001000: c3                    ret',
                f'   180001000: {encoded}    {gnu}\n   180001002: c3    ret'))
            for mutant in mutants:
                result = {'procedure': {'name': 'ghost_scale', 'address': '0x180001000',
                    'body': {'available': True, 'total_bytes': 3, 'span_bytes': 3,
                             'ranges': [{'start': '0x180001000', 'end': '0x180001002'}]}},
                    'instructions': ['0x180001000: ' + mutant, '0x180001002: RET']}
                with self.subTest(mutant=mutant), self.assertRaises(RuntimeError):
                    validate_result(result, 'instructions', 'ghost_scale', facts)

    def test_instruction_lane_does_not_require_or_claim_decompilation(self):
        result={'procedure':self.result['procedure'],'instructions':self.result['assembly']}
        actual=validate_result(result,'instructions','ghost_score',self.facts)
        self.assertEqual(actual['instruction_count'],2)
        self.assertNotIn('pseudocode',result)


if __name__=='__main__':
    unittest.main()
