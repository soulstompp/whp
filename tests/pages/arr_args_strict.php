<?php
declare(strict_types=1);
// Wave 10c: what the array functions take under strict types.
function e($t) { echo get_class($t), ': ', $t->getMessage(), ' (', count($t->getTrace()), ")\n"; }
try { array_chunk([1, 2, 3], '2'); } catch (TypeError $t) { e($t); }
try { array_chunk([1, 2, 3], 2, 1); } catch (TypeError $t) { e($t); }
try { array_pad([1], 2.0, 0); } catch (TypeError $t) { e($t); }
try { range('1', '3', '1'); } catch (TypeError $t) { e($t); }
try { range(true, 2); } catch (TypeError $t) { e($t); }
try { array_column([['a' => 1]], 1.0); } catch (TypeError $t) { e($t); }
try { array_unique([1], '2'); } catch (TypeError $t) { e($t); }
try { sizeof([1], '1'); } catch (TypeError $t) { e($t); }
try { array_change_key_case([], false); } catch (TypeError $t) { e($t); }
var_dump(range(1, 3, 1.0), range(1.0, 2), range('a', 'c'), range('1', '3'), array_column([['a' => 1]], 'a', null), array_pad([], 2, null), array_merge([1], [2]), key_exists(1.0, [1 => 1]), key_exists(true, [1 => 1]));
