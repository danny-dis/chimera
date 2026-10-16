"""UI-only static contract check: deliberately does not start an API or browser."""
from html.parser import HTMLParser
import json
from pathlib import Path


class Document(HTMLParser):
    def __init__(self):
        super().__init__()
        self.tags = []
        self.text = []

    def handle_starttag(self, tag, attrs):
        self.tags.append((tag, dict(attrs)))

    def handle_data(self, data):
        self.text.append(data)


def ui_checks(repo):
    source = (repo / 'index.html').read_text(encoding='utf-8')
    document = Document()
    document.feed(source)
    tags = document.tags
    assert any(tag == 'html' and attrs.get('lang') == 'en' for tag, attrs in tags)
    assert any(tag == 'form' for tag, _ in tags)
    assert any(tag == 'input' and attrs.get('aria-label') == 'Task title'
               for tag, attrs in tags), 'accessible task title input missing'
    assert any(tag == 'button' for tag, _ in tags) and 'Add task' in document.text
    assert any(tag == 'ul' and attrs.get('aria-label') == 'Tasks' for tag, attrs in tags)
    assert any(attrs.get('role') == 'status' and attrs.get('aria-live') == 'polite'
               for _, attrs in tags), 'live status missing'
    assert any(tag == 'meta' and attrs.get('name') == 'viewport' for tag, attrs in tags)
    assert any(tag == 'link' and attrs.get('rel') == 'icon'
               and attrs.get('href', '').startswith('data:') for tag, attrs in tags)
    for required in ['fetch(', '/api/tasks', 'POST', 'PATCH', 'Complete ${task.title}',
                     'text.textContent=task.title', "check.type='checkbox'", 'check.checked=task.done']:
        assert required in source, f'UI contract token missing: {required}'
    assert 'innerHTML' not in source, 'unsafe task title rendering'
    return ['ui-static-accessible-controls', 'ui-static-live-status',
            'ui-static-api-bindings', 'ui-static-textcontent-rendering',
            'ui-static-responsive-document']


if __name__ == '__main__':
    print(json.dumps({'passed': ui_checks(Path.cwd())}))
