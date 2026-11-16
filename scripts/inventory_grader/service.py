"""Inventory protocol and listener checks around the qualified service lifetime."""
from task_app_grader.service import Server
from bridge_common import BridgeError, parse_json
from .api import OracleFailure
from .listeners import verify_listeners


def inventory_endpoint(line):
    try:
        value = parse_json(line)
    except BridgeError as error:
        raise OracleFailure('startup-protocol', 'invalid startup JSON') from error
    if (type(value) is not dict or value.get('host') != '127.0.0.1'
            or type(value.get('port')) is not int or not 1 <= value['port'] <= 65535):
        raise OracleFailure('startup-protocol', 'literal loopback host and integer bound port required')
    return 'http://127.0.0.1:' + str(value['port'])


class InventoryService:
    def __init__(self, app, python, db, output, *, port=0):
        self.server = Server(app, python, db, output, port=port, endpoint_parser=inventory_endpoint)
        self.listeners = []

    def __enter__(self):
        base_url = self.server.__enter__()
        try:
            self.listeners = verify_listeners(self.server.owner, base_url)
        except BaseException:
            self.server.__exit__(None, None, None)
            raise
        return base_url

    def __exit__(self, *exception):
        return self.server.__exit__(*exception)
