"""Outcome-independent conversion of public SQuAD v2 human labels."""
import hashlib
import re


def digest(raw):
    return 'sha256:' + hashlib.sha256(raw).hexdigest()


def order(seed, value):
    return hashlib.sha256((seed + '\0' + value).encode('utf-8')).hexdigest()


def answer_interval(context, answers):
    if len(answers) < 2:
        raise ValueError('at least two concordant published annotations required')
    spans = set()
    for answer in answers:
        start, text = answer['answer_start'], answer['text']
        if type(start) is not int or start < 0 or not isinstance(text, str) or not text:
            raise ValueError('invalid answer start/text')
        if context[start:start + len(text)] != text:
            raise ValueError('answer does not match original source')
        spans.add((start, text))
    if len(spans) != 1:
        raise ValueError('alternative gold spans are unsupported')
    start, text = next(iter(spans))
    if context.find(text) != start or context.find(text, start + 1) != -1:
        raise ValueError('alternative source occurrences are unsupported')
    size = len(text.encode('utf-8'))
    if not 1 <= size <= 128:
        raise ValueError('answer span outside predeclared pilot bound')
    first = len(context[:start].encode('utf-8'))
    return first, first + size


def compile_split(title, paragraph_index, paragraph, seed):
    context = paragraph['context']
    raw = context.encode('utf-8')
    if not 768 <= len(raw) <= 4096:
        raise ValueError('paragraph outside predeclared length bounds')
    source_id = 'paragraph-' + digest(raw)[7:31]
    family = 'article-' + order('squad-article-family', title)[:24]
    positives, negatives, excluded = [], [], []
    seen = set()
    for qa in paragraph['qas']:
        identity = qa['id']
        if not isinstance(identity, str) or not re.fullmatch(r'[A-Za-z0-9._-]{1,128}', identity):
            raise ValueError('invalid query identity')
        if identity in seen:
            raise ValueError('duplicate query identity')
        seen.add(identity)
        if type(qa['is_impossible']) is not bool:
            raise ValueError('explicit human answerability label required')
        if not qa['question'] or len(qa['question'].encode('utf-8')) > 4096:
            raise ValueError('question outside protocol bounds')
        query = {'id': identity, 'family': family, 'query': qa['question']}
        if qa['is_impossible']:
            if qa['answers']:
                raise ValueError('negative label contradicts nonempty gold answers')
            query.update(cohort='unanswerable', obligations=[])
            negatives.append(query)
        else:
            try:
                start, end = answer_interval(context, qa['answers'])
            except ValueError as error:
                excluded.append({'query_id': identity, 'reason': str(error)})
                continue
            query.update(cohort='answerable', obligations=[{
                'source_id': source_id, 'start_byte': start, 'end_byte': end}])
            positives.append(query)
    if len(positives) < 4 or len(negatives) < 2:
        raise ValueError('requires four eligible positives and two gold negatives')
    selected = []
    for values, count in [(positives, 4), (negatives, 2)]:
        selected.extend(sorted(values, key=lambda q: order(seed, q['id']))[:count])
    selected.sort(key=lambda q: order(seed + '-query-order', q['id']))
    path = re.sub(r'[^A-Za-z0-9._-]', '_', title)
    manifest = {'schema_version': 1, 'context_byte_budget': 512,
                'sources': [{'id': source_id, 'path': 'wikipedia/' + path + '.txt',
                             'text': context, 'digest': digest(raw)}],
                'queries': selected}
    provenance = {'title': title, 'paragraph_index': paragraph_index,
                  'source_digest': digest(raw), 'label_origin': 'published-human-annotations',
                  'positive_rule': 'all supplied gold annotations agree on one unique occurrence',
                  'negative_scope': 'one paragraph is the entire split corpus',
                  'selected_question_ids': [q['id'] for q in selected],
                  'eligible_positive_count': len(positives), 'negative_count': len(negatives),
                  'excluded_questions': excluded,
                  'local_human_readjudication': False,
                  'model_training_exposure': 'unknown; public benchmark'}
    return manifest, provenance


def select_splits(dataset, seed):
    if dataset.get('version') != 'v2.0':
        raise ValueError('SQuAD v2.0 required')
    eligible = []
    for article in dataset['data']:
        for index, paragraph in enumerate(article['paragraphs']):
            try:
                manifest, provenance = compile_split(article['title'], index, paragraph, seed)
            except ValueError:
                continue
            key = order(seed, article['title'] + '\0' + str(index) + '\0' + provenance['source_digest'])
            eligible.append((key, manifest, provenance))
    result, titles, sources, query_ids = {}, set(), set(), set()
    for _, manifest, provenance in sorted(eligible, key=lambda item: item[0]):
        ids = {q['id'] for q in manifest['queries']}
        if (provenance['title'] in titles or provenance['source_digest'] in sources
                or ids.intersection(query_ids)):
            continue
        name = ['exploration', 'development', 'confirmation'][len(result)]
        result[name] = manifest, provenance
        titles.add(provenance['title'])
        sources.add(provenance['source_digest'])
        query_ids.update(ids)
        if len(result) == 3:
            return result
    raise ValueError('insufficient article/source/query-disjoint eligible paragraphs')
