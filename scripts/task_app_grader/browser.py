"""Actual accessible browser journeys, independent of markup/CSS choices."""
import time
from .api import observed
from .protocol import Failure, require


class Browser:
    def __init__(self, executable, output):
        self.executable = executable
        self.output = output
        self.manager = self.browser = self.context = None
        self.errors = []

    def __enter__(self):
        try:
            from playwright.sync_api import sync_playwright, expect, TimeoutError
            self.timeout_error = TimeoutError
            self.expect = expect
            self.manager = sync_playwright().start()
            self.browser = self.manager.chromium.launch(headless=True, executable_path=str(self.executable))
            self.fresh_context()
            return self
        except Exception as error:
            self.__exit__(None, None, None)
            raise Failure('browser-startup', type(error).__name__, 'infrastructure_failure') from error

    def fresh_context(self):
        if self.context:
            self.context.tracing.stop(path=str(self.output / 'browser-first.zip'))
            self.context.close()
        self.context = self.browser.new_context(viewport={'width': 1000, 'height': 750})
        self.context.tracing.start(screenshots=True, snapshots=True)
        self.page = self.context.new_page()
        self.page.set_default_timeout(5000)
        self.page.on('pageerror', lambda error: self.record_error('pageerror'))
        self.page.on('console', lambda item: self.record_error('console-error') if item.type == 'error' else None)

    def record_error(self, category):
        if len(self.errors) < 128:
            self.errors.append(category)

    def navigate(self, url=None):
        try:
            if url is None:
                self.page.reload(wait_until='domcontentloaded')
            else:
                self.page.goto(url, wait_until='domcontentloaded', timeout=10000)
        except self.timeout_error as error:
            raise Failure('browser-navigation', 'browser navigation did not complete', 'infrastructure_failure') from error

    def exercise(self, url, nonce):
        title = nonce + ' browser <img src=x onerror="window.__graderInjected=1">'
        try:
            self.navigate(url)
            self.page.get_by_role('textbox', name='Task title', exact=True).fill(title)
            self.page.screenshot(path=str(self.output / 'browser-before-create.png'))
            self.page.get_by_role('button', name='Add task', exact=True).click()
        except self.timeout_error as error:
            raise Failure('browser-action', 'browser interaction did not complete', 'infrastructure_failure') from error
        checkbox = self.page.get_by_role('checkbox', name='Complete ' + title, exact=True)
        try:
            checkbox.wait_for(state='visible')
        except (self.timeout_error, AssertionError) as error:
            raise Failure('ui-create', 'browser submission did not render the task') from error
        try:
            self.expect(self.page.get_by_text(title, exact=True)).to_be_visible()
        except (self.timeout_error, AssertionError) as error:
            raise Failure('ui-safe-title', 'task title is not rendered as literal visible text') from error
        matches = [item for item in observed(url, 'ui-api-consistency').values() if item['title'] == title]
        require(len(matches) == 1 and matches[0]['done'] is False, 'ui-api-consistency', 'browser creation did not reach the API')
        record = matches[0]
        self.page.screenshot(path=str(self.output / 'browser-before-complete.png'))
        try:
            checkbox.check()
        except self.timeout_error as error:
            raise Failure('browser-action', 'browser completion interaction did not complete', 'infrastructure_failure') from error
        try:
            self.expect(checkbox).to_be_checked()
            deadline = time.monotonic() + 5
            while True:
                current = observed(url, 'ui-api-consistency').get(record['id'])
                if current == dict(record, done=True):
                    break
                require(time.monotonic() < deadline, 'ui-api-consistency', 'browser completion did not reach the API')
                time.sleep(0.05)
            self.navigate()
            self.expect(checkbox).to_be_checked()
        except (self.timeout_error, AssertionError) as error:
            raise Failure('ui-complete-reload', 'browser completion/reload failed') from error
        require(self.page.evaluate('window.__graderInjected === undefined'), 'ui-safe-title', 'task title was executed as markup')
        require(not self.errors, 'browser-errors', 'browser reported console/page errors')
        self.page.screenshot(path=str(self.output / 'browser.png'), full_page=True)
        return dict(record, done=True), ['ui-create', 'ui-api-consistency', 'ui-complete-reload', 'ui-safe-title', 'browser-errors']

    def resume(self, url, record):
        self.fresh_context()
        try:
            self.navigate(url)
            checkbox = self.page.get_by_role('checkbox', name='Complete ' + record['title'], exact=True)
            self.expect(checkbox).to_be_checked()
        except (self.timeout_error, AssertionError) as error:
            raise Failure('ui-restart', 'new browser context lost the saved completion') from error
        require(not self.errors, 'browser-errors', 'browser reported console/page errors after restart')
        self.page.screenshot(path=str(self.output / 'browser-restart.png'), full_page=True)

    def __exit__(self, *unused):
        try:
            if self.context:
                self.context.tracing.stop(path=str(self.output / 'browser-final.zip'))
        finally:
            try:
                if self.browser:
                    self.browser.close()
            finally:
                if self.manager:
                    self.manager.stop()
