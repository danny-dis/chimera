"""Observe TCP bind addresses of the live owned service process family."""
import psutil

from .api import OracleFailure, _port


def verify_listeners(owner, base_url: str) -> list[dict]:
    """Require the announced port to belong to the live owned, IPv4-loopback family.

    Ownership comes from the caller's qualified process lifetime. This samples
    current sockets; it is not continuous monitoring or hostile-child isolation.
    """
    port = _port(base_url)
    try:
        if owner.process.poll() is not None:
            raise OracleFailure('service-listener-ownership', 'Owned service exited before inspection',
                                'infrastructure_failure')
        root = psutil.Process(owner.process.pid)
        processes = [root] + root.children(recursive=True)
        rows = []
        for process in processes:
            if not process.is_running():
                raise OracleFailure('service-listener-ownership', 'Owned process changed during inspection',
                                    'infrastructure_failure')
            for connection in process.net_connections(kind='tcp'):
                if connection.status == psutil.CONN_LISTEN:
                    rows.append(dict(pid=process.pid, host=connection.laddr.ip,
                                     port=connection.laddr.port))
        if owner.process.poll() is not None:
            raise OracleFailure('service-listener-ownership', 'Owned service exited during inspection',
                                'infrastructure_failure')
    except (psutil.Error, OSError) as error:
        raise OracleFailure('service-listener-ownership', type(error).__name__,
                            'infrastructure_failure') from error
    if not any(row['port'] == port for row in rows):
        raise OracleFailure('service-listener-ownership', 'Announced port is not an observed owned listener',
                            'infrastructure_failure')
    if any(row['host'] != '127.0.0.1' for row in rows):
        raise OracleFailure('service-binding', 'Owned service listens beyond literal IPv4 loopback')
    unique = {(row['pid'], row['host'], row['port']) for row in rows}
    return [dict(pid=pid, host=host, port=value) for pid, host, value in sorted(unique)]
