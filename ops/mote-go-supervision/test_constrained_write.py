import json
import unittest
from broker import MercuryBroker
from test_broker import BrokerTests


class ConstrainedWriteTests(unittest.TestCase):
    def test_exact_write_schema_has_all_fields_required(self):
        seen=[]
        def transport(payload):
            seen.append(payload)
            return {'choices':[{'finish_reason':'stop','message':{'content':json.dumps({'action':'write_file','path':'internal/agent/x.go','content':'package agent\n'})}}],'usage':{'total_tokens':7}}
        with MercuryBroker(transport, action_schema=True, write_target='internal/agent/x.go') as broker:
            code,_=BrokerTests().request(broker,{'model':'mercury-3','messages':[]})
            self.assertEqual(code,200)
            schema=seen[0]['response_format']['json_schema']['schema']
            self.assertEqual(set(schema['required']),{'action','path','content'})
            self.assertEqual(schema['properties']['action']['enum'],['write_file'])
            self.assertEqual(schema['properties']['path']['enum'],['internal/agent/x.go'])
            self.assertFalse(schema['additionalProperties'])
            self.assertNotIn('stop',seen[0])

    def test_ignoring_schema_cannot_dispatch_unowned_or_nonwrite_action(self):
        cases=[{'action':'read_file','path':'input'}, {'action':'write_file','path':'other.go','content':'no'}]
        for action in cases:
            with self.subTest(action=action):
                def transport(payload):
                    return {'choices':[{'finish_reason':'stop','message':{'content':json.dumps(action)}}],'usage':{'total_tokens':11}}
                with MercuryBroker(transport, action_schema=True, write_target='internal/agent/x.go') as broker:
                    code,_=BrokerTests().request(broker,{'model':'mercury-3','messages':[]})
                    self.assertEqual(code,502)
                    self.assertEqual(broker.tokens,11)


if __name__=='__main__':
    unittest.main(verbosity=2)
