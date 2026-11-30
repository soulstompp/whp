<?php
// Wave 10c: arrays holding the greatest int key, which has no next key after it.
function e($t) { echo get_class($t), ': ', $t->getMessage(), "\n"; }
var_dump(array_chunk([PHP_INT_MAX => 1, 2 => 3], 1, true), array_pad([PHP_INT_MAX => 1], 2, 0), array_pad([PHP_INT_MAX => 1], -3, 0), array_merge([PHP_INT_MAX => 1], [PHP_INT_MAX => 2]));
var_dump(array_column([[PHP_INT_MAX => 'a', 'k' => PHP_INT_MAX], [0 => 'b']], PHP_INT_MAX, 'k'), array_column([['k' => PHP_INT_MAX, 'v' => 1], ['v' => 2], ['v' => 3, 'k' => 4]], 'v', 'k'));
var_dump(array_replace([PHP_INT_MAX => 1], [5 => 2]), array_flip([PHP_INT_MAX => PHP_INT_MAX]), array_combine([PHP_INT_MAX, PHP_INT_MIN], [1, 2]), array_fill_keys([PHP_INT_MAX, '9223372036854775807', '9223372036854775808'], 0));
try { array_merge_recursive(['a' => [PHP_INT_MAX => 1]], ['a' => [2]]); } catch (Error $t) { e($t); }
var_dump(array_merge_recursive(['a' => [PHP_INT_MAX => 1]], ['a' => ['k' => 2]]));
var_dump(range(PHP_INT_MAX - 1, PHP_INT_MAX), array_key_last([PHP_INT_MIN => 1, PHP_INT_MAX => 2]), array_is_list([PHP_INT_MAX => 1]));
