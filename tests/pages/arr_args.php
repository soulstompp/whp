<?php
// Wave 10c: what the array functions take, outside strict types: conversions, named arguments,
// spreads, and what PHP throws for a wrong type or count.
function e($t) { echo get_class($t), ': ', $t->getMessage(), ' (', count($t->getTrace()), ")\n"; }
var_dump(array_chunk([1, 2, 3], '2'), array_chunk([1, 2, 3], 2.0, 1), array_pad([1], '3', 0), array_unique([1, '1'], '2'), array_change_key_case(['a' => 1], true));
var_dump(range('1', '3', '1'), range(true, 2), array_column([['a' => 1, 'b' => 2]], 'a', 2.0), array_key_first(array: ['q' => 1]));
var_dump(array_column(array: [['a' => 1]], column_key: 'a'), array_pad(value: 'z', length: 2, array: []), range(end: 3, start: 1), range(1, 7, step: 3), array_unique([1, 1.0, '1'], flags: SORT_REGULAR));
var_dump(array_merge(...[[1], ['a' => 2]]), array_diff(...[[1, 2, 3], [2]]), array_intersect_key(...['array' => ['a' => 1, 'b' => 2]]), sizeof(value: [1, 2]), key_exists(key: 'a', array: ['a' => 1]));
try { array_merge([1], 5); } catch (TypeError $t) { e($t); }
try { array_merge(5); } catch (TypeError $t) { e($t); }
try { array_diff([], [], 5); } catch (TypeError $t) { e($t); }
try { array_chunk([], 'x'); } catch (TypeError $t) { e($t); }
try { array_unique([], 'x'); } catch (TypeError $t) { e($t); }
try { array_pad([], 'x', 1); } catch (TypeError $t) { e($t); }
try { array_first(5); } catch (TypeError $t) { e($t); }
try { sizeof(); } catch (ArgumentCountError $t) { e($t); }
try { key_exists(1); } catch (ArgumentCountError $t) { e($t); }
try { array_diff(); } catch (ArgumentCountError $t) { e($t); }
try { array_replace(); } catch (ArgumentCountError $t) { e($t); }
try { array_flip([], 1); } catch (ArgumentCountError $t) { e($t); }
try { range([], 1); } catch (TypeError $t) { e($t); }
try { range(1, new stdClass); } catch (TypeError $t) { e($t); }
try { range(1, 2, []); } catch (TypeError $t) { e($t); }
try { array_column([], []); } catch (TypeError $t) { e($t); }
try { array_column([], 'a', []); } catch (TypeError $t) { e($t); }
try { sizeof(5); } catch (TypeError $t) { e($t); }
try { sizeof([1], []); } catch (TypeError $t) { e($t); }
try { key_exists([], []); } catch (TypeError $t) { e($t); }
try { key_exists(new stdClass, []); } catch (TypeError $t) { e($t); }
try { key_exists(1, 5); } catch (TypeError $t) { e($t); }
try { array_combine([1], 2); } catch (TypeError $t) { e($t); }
try { array_key_last(null); } catch (TypeError $t) { e($t); }
try { array_is_list('x'); } catch (TypeError $t) { e($t); }
var_dump(array_unique(array: [1, 1]), array_pad(length: -2, value: 0, array: [5]), array_column([['a' => 1, 'b' => 2]], index_key: 'b', column_key: 'a'), range(1, 2, step: 0.5), array_chunk(preserve_keys: true, length: 1, array: ['k' => 1]));
var_dump(array_change_key_case(case: CASE_UPPER, array: ['a' => 1]), array_combine(values: [1], keys: ['k']), array_fill_keys(value: 0, keys: ['a']), sizeof(mode: 1, value: [[1]]));
