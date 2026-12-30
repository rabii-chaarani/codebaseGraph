import unittest

from navigation import p95, checked


class Navigation(unittest.TestCase):
    def test_nearest_rank(self):
        self.assertEqual(p95(list(range(100, 0, -1))), 95)
        with self.assertRaises(ValueError):
            p95([1] * 99)

    def test_errors_never_count_as_fast_requests(self):
        for result in ({'error':{}}, {'result':{'isError': True}}, {'result':{}}):
            with self.assertRaises(ValueError):
                checked(result)
        self.assertEqual(checked({'result':{'structuredContent':{'nodes':[1]}}}), {'nodes':[1]})

    def test_incomplete_results_are_rejected(self):
        from navigation import verify
        for result in ({'complete':False}, {'complete':True, 'issues':{}, 'matches':[], 'truncated':False}):
            with self.assertRaises(ValueError):
                verify(b'', {'nodes':[], 'truncated':False}, {'nodes':[]}, result)
