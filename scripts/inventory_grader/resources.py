"""Page-request guard composed with Browser; not backend egress/hostile isolation."""
from urllib.parse import urlsplit

from task_app_grader.browser import Browser
from task_app_grader.evidence import new_json
from .api import OracleFailure, _port


class LocalBrowser:
    def __init__(self, executable, output):
        self.inner = Browser(executable, output)
        self.output = output
        self.base = None
        self.events = []
        self.overflow = False
        self.route_failed = False
        self.external = False

    @property
    def page(self):
        return self.inner.page

    @property
    def expect(self):
        return self.inner.expect

    @property
    def timeout_error(self):
        return self.inner.timeout_error

    def _record(self, kind, value):
        if len(self.events) >= 128:
            self.overflow = True
        else:
            self.events.append(dict(kind=kind, value=value[:1024], base=self.base))

    def allow(self, url):
        _port(url)
        self.base = url

    def _route(self, route):
        # Callbacks retain failures; exceptions must not escape the event dispatcher.
        try:
            url = route.request.url
            parsed = urlsplit(url)
            allowed = parsed.scheme in ('data', 'blob', 'about') or (
                self.base is not None and parsed.scheme == 'http'
                and parsed.netloc == self.base[len('http://'):])
            if allowed:
                route.continue_()
            else:
                self.external = True
                self._record('blocked-resource', url)
                route.abort()
        except BaseException as error:
            self.route_failed = True
            self._record('route-error', type(error).__name__)
            try:
                route.abort()
            except BaseException as abort_error:
                self._record('route-abort-error', type(abort_error).__name__)

    def _install(self):
        try:
            self.page.route('**/*', self._route)
        except Exception as error:
            self.route_failed = True
            self._record('route-install-error', type(error).__name__)
            raise OracleFailure('browser-resource-guard', 'Cannot install page resource guard',
                                'infrastructure_failure') from error

    def __enter__(self):
        self.inner.__enter__()
        try:
            self._install()
        except BaseException:
            self.__exit__(None, None, None)
            raise
        return self

    def fresh_context(self):
        self.inner.fresh_context()
        self._install()

    def navigate(self, url=None):
        return self.inner.navigate(url)

    def ensure_local(self):
        if self.route_failed:
            raise OracleFailure('browser-resource-guard', 'Resource route callback/install failed',
                                'infrastructure_failure')
        if self.external or self.overflow:
            raise OracleFailure('ui-external-resource', 'Nonlocal page resource or resource retention overflow')

    def __exit__(self, *exception):
        try:
            try:
                result = self.inner.__exit__(*exception)
            except BaseException as error:
                raise OracleFailure('browser-cleanup', 'Browser lifetime closure unverified', 'unknown') from error
            self.ensure_local()
            return result
        finally:
            new_json(self.output / 'inventory-resources.json', dict(
                schema_version=1, scope='page request routing only; not backend egress or hostile isolation',
                events=self.events, overflow=self.overflow, route_failed=self.route_failed,
                external_resource=self.external, base=self.base))
