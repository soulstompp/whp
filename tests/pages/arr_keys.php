<?php
// Wave 10c: keys, their case, the first and the last, lists, flips, counts, filled keys, combined.
class K {}
class C implements Countable { function count(): int { return 7; } }
function e($t) { echo get_class($t), ': ', $t->getMessage(), "\n"; }
echo "-- array_change_key_case\n";
var_dump(array_change_key_case(['A' => 1, 'a' => 2, 'B' => 3, 5 => 4, "\xc9t\xe9" => 5, 'Ab' => 6], CASE_UPPER));
var_dump(array_change_key_case(['A' => 1, 'a' => 2, 'b' => 3, 'B' => 4]));
var_dump(array_change_key_case(['a' => 1, 'B' => 2], 5), array_change_key_case(['a' => 1, 'B' => 2], -1));
var_dump(array_change_key_case(['10' => 1, 'X1' => 2, '' => 3, '-0' => 4]), array_change_key_case([]));
var_dump(array_change_key_case(['a' => [1, ['B' => 2]]], CASE_UPPER));
$x = 1; $r = array_change_key_case(['K' => &$x, 'j' => 2]); $x = 9; var_dump($r);
echo "-- first, last\n";
var_dump(array_key_first([]), array_key_last([]), array_first([]), array_last([]));
var_dump(array_key_first(['a' => 1, 2, 3]), array_key_last(['a' => 1, 2, 3]), array_first(['a' => 1, 2, 3]), array_last(['a' => 1, 2, 3]));
$h = [1, 2, 3, 4]; unset($h[0], $h[3]); var_dump(array_key_first($h), array_key_last($h), array_first($h), array_last($h));
$n = [[1, 2], 'k' => [3]]; $f = array_first($n); $f[] = 9; var_dump($n, array_last($n));
var_dump(array_key_last([-5 => 'a', '-6' => 'b']));
echo "-- array_is_list\n";
var_dump(array_is_list([]), array_is_list([1, 2]), array_is_list([1 => 1]), array_is_list(['0' => 1, '1' => 2]), array_is_list(['a' => 1]), array_is_list([1 => 'b', 0 => 'a']));
$l = [1, 2, 3]; unset($l[1]); var_dump(array_is_list($l));
$l = [1, 2, 3]; unset($l[2]); var_dump(array_is_list($l));
echo "-- key_exists, sizeof\n";
var_dump(key_exists('a', ['a' => null]), key_exists(1, ['1' => 0]), key_exists('1', [1 => 0]), key_exists('01', [1 => 0]), key_exists(true, [1 => 0]), key_exists(false, [1 => 0]), key_exists(2.0, [2 => 0]), key_exists('x', []));
try { key_exists([], []); } catch (TypeError $t) { e($t); }
var_dump(sizeof([]), sizeof([1, [2, 3]]), sizeof([1, [2, 3]], COUNT_RECURSIVE), sizeof(['a' => [], 'b' => [[]]], 1));
var_dump(sizeof(new C), sizeof(new C, COUNT_RECURSIVE));
try { sizeof([1], 5); } catch (ValueError $t) { e($t); }
try { sizeof(5); } catch (TypeError $t) { e($t); }
echo "-- array_flip\n";
var_dump(array_flip(['a', 'b', 'a', 1, '1', '01', -0 => 'z']));
var_dump(array_flip(['a' => '1.5', 'b' => ' 1', 'c' => '-0', 'd' => '-5', 'e' => '9223372036854775808', 'f' => '9223372036854775807', 'g' => '']));
var_dump(array_flip([]));
echo "-- array_count_values\n";
var_dump(array_count_values(['a', 'b', 'a', 1, '1', 1, '01', 'A', '', '']));
var_dump(array_count_values([]));
echo "-- array_fill_keys\n";
var_dump(array_fill_keys(['a', 1, '1', 1.5, true, false, null, '08', 2.0, -0.0, 0.1 + 0.2, 1e20, 1e15, -1e-7], 'v'));
var_dump(array_fill_keys([], 1), array_fill_keys(['a', 'b'], [1, 2]));
try { array_fill_keys([1, new stdClass], 0); } catch (Error $t) { e($t); }
echo "-- array_combine\n";
var_dump(array_combine(['a', 1, '1', 1.5, true, null, '08', 2.0, 'a'], [1, 2, 3, 4, 5, 6, 7, 8, 9]));
var_dump(array_combine([], []), array_combine(['x' => 'k', 'y' => 'l'], ['p' => [1], 'q' => 2]));
try { array_combine([1], []); } catch (ValueError $t) { e($t); }
try { array_combine([new K], [1]); } catch (Error $t) { e($t); }
$y = 1; $r = array_combine(['k', 'm'], [&$y, 2]); $y = 7; var_dump($r);
$y = 1; $r = array_combine(['k', 'k'], [&$y, 2]); $y = 7; var_dump($r);
echo "-- bytes past 0x7F\n";
var_dump(array_count_values(['1.5', ' 1', '1', '-0', '0', '-1', '9223372036854775808', '9223372036854775807', 'é']));
var_dump(array_change_key_case(["\xc9" => 1, "\xe9" => 2, 'ÀB' => 3], CASE_LOWER), array_change_key_case(["\xc9" => 1, "\xe9" => 2, 'àb' => 3], CASE_UPPER));
var_dump(array_unique(["\xc9", "\xe9", 'É', 'é', 'Ab', 'aB'], SORT_STRING | SORT_FLAG_CASE));
