import copy
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from squad_data import answer_interval, compile_split, select_splits


def paragraph():
    context = 'Préface 🧪. ' + ('Background material about the observatory. ' * 25)
    context += 'The instrument is called Aurora and the director is Nia.'
    questions = []
    for index, text in enumerate(['Aurora', 'Nia', 'instrument', 'director']):
        answer = {'text': text, 'answer_start': context.index(text)}
        questions.append({'id': 'positive-' + str(index), 'question': 'Locate ' + text,
                          'answers': [answer.copy(), answer.copy()], 'is_impossible': False})
    for index in range(2):
        questions.append({'id': 'negative-' + str(index), 'question': 'Which absent detail ' + str(index),
                          'answers': [], 'is_impossible': True,
                          'plausible_answers': [{'text': 'Aurora', 'answer_start': context.index('Aurora')}]})
    return {'context': context, 'qas': questions}


class AnswerIntervals(unittest.TestCase):
    def test_character_offsets_are_converted_without_normalization(self):
        text = '🧪 café then café'
        answer = {'text': 'café', 'answer_start': 2}
        span = answer_interval(text, [answer, answer.copy()])
        self.assertEqual(text.encode()[span[0]:span[1]], 'café'.encode())
        self.assertNotEqual(span[0], answer['answer_start'])

    def test_changed_answer_or_bounds_are_rejected(self):
        for answer in [{'text': 'no', 'answer_start': 0}, {'text': 'x', 'answer_start': -1},
                       {'text': 'x', 'answer_start': True}]:
            with self.subTest(answer=answer), self.assertRaises(ValueError):
                answer_interval('x', [answer, answer.copy()])

    def test_alternative_spans_and_repeated_occurrences_are_rejected(self):
        with self.assertRaises(ValueError):
            answer_interval('red blue', [{'text': 'red', 'answer_start': 0},
                                         {'text': 'blue', 'answer_start': 4}])
        with self.assertRaises(ValueError):
            answer_interval('red red', [{'text': 'red', 'answer_start': 0}] * 2)

    def test_overlapping_alternative_occurrences_are_rejected(self):
        for context, text, start in [('banana', 'ana', 1), ('aaaa', 'aaa', 0)]:
            answer = {'text': text, 'answer_start': start}
            with self.subTest(context=context), self.assertRaises(ValueError):
                answer_interval(context, [answer, answer.copy()])

    def test_single_annotation_is_not_consensus(self):
        with self.assertRaises(ValueError):
            answer_interval('red', [{'text': 'red', 'answer_start': 0}])


class SplitCompilation(unittest.TestCase):
    def test_one_paragraph_is_the_entire_negative_judgment_scope(self):
        document, provenance = compile_split('Article', 0, paragraph(), 'seed')
        self.assertEqual(len(document['sources']), 1)
        self.assertEqual(document['context_byte_budget'], 512)
        self.assertEqual(len(document['queries']), 6)
        self.assertEqual(sum(not q['obligations'] for q in document['queries']), 2)
        self.assertEqual(document['sources'][0]['text'], paragraph()['context'])
        self.assertEqual(provenance['label_origin'], 'published-human-annotations')
        for q in document['queries']:
            self.assertNotIn('plausible_answers', q)

    def test_inconsistent_negative_label_is_rejected(self):
        data = paragraph()
        data['qas'][-1]['answers'] = [{'text': 'Nia', 'answer_start': data['context'].index('Nia')}]
        with self.assertRaises(ValueError):
            compile_split('Article', 0, data, 'seed')

    def test_duplicate_query_identity_is_rejected(self):
        data = paragraph()
        data['qas'][-1]['id'] = data['qas'][0]['id']
        with self.assertRaises(ValueError):
            compile_split('Article', 0, data, 'seed')

    def test_selection_is_deterministic_and_article_disjoint(self):
        articles = []
        for index in range(5):
            item = paragraph()
            item['context'] += ' Unique article ' + str(index)
            for q in item['qas']:
                q['id'] += '-' + str(index)
            articles.append({'title': 'Article ' + str(index), 'paragraphs': [item]})
        dataset = {'version': 'v2.0', 'data': articles}
        result = select_splits(dataset, 'seed')
        shuffled = copy.deepcopy(dataset)
        shuffled['data'].reverse()
        self.assertEqual(result, select_splits(shuffled, 'seed'))
        self.assertEqual(len({p['title'] for _, p in result.values()}), 3)
        self.assertEqual(len({m['sources'][0]['digest'] for m, _ in result.values()}), 3)

    def test_insufficient_independent_articles_is_rejected(self):
        dataset = {'version': 'v2.0', 'data': [{'title': 'One', 'paragraphs': [paragraph()]}]}
        with self.assertRaises(ValueError):
            select_splits(dataset, 'seed')


if __name__ == '__main__':
    unittest.main()
