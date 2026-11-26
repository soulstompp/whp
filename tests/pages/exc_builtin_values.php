<?php
// What PHP's built-ins throw for the values of their arguments.
function show($t) { echo get_class($t), ": ", $t->getMessage(), " @", $t->getLine(), " code=", $t->getCode(), "\n", $t->getTraceAsString(), "\n"; }
foreach ([-1, 0, 1, 2, 3, 4, 9, 10] as $m) { try { echo $m, ": ", round(2.5, 0, $m), "\n"; } catch (Throwable $t) { echo $m, ": "; show($t); } }
foreach ([["abc", 2, ""], ["abc", 5, ""], ["abc", 2, "x", 9], ["abc", 5, "x", 9], ["abc", 5, "", 9], ["abc", -1, ""], ["abc", 4, "x", -1]] as $a) { try { var_dump(str_pad($a[0], $a[1], $a[2], $a[3] ?? STR_PAD_RIGHT)); } catch (Throwable $t) { show($t); } }
foreach ([["", "abc"], ["", ""], ["a", "abc", 0], ["", "abc", -1]] as $a) { try { var_dump(explode($a[0], $a[1], $a[2] ?? PHP_INT_MAX)); } catch (Throwable $t) { show($t); } }
foreach ([["abc", "", 0], ["abc", "", 3], ["abc", "", 4], ["abc", "b", 4], ["abc", "b", -4], ["abc", "b", -3], ["", "", 0], ["", "", 1], ["abc", "x", 3]] as $a) { try { var_dump(strpos($a[0], $a[1], $a[2])); } catch (Throwable $t) { show($t); } }
foreach ([[0, -1, 1], [0, 0, 1], [0, 2147483648, 1], [5, PHP_INT_MAX, 1]] as $a) { try { $r = array_fill($a[0], $a[1], $a[2]); echo count($r), "\n"; } catch (Throwable $t) { show($t); } }
foreach ([["x", -1], ["", -1], ["x", 0]] as $a) { try { var_dump(str_repeat($a[0], $a[1])); } catch (Throwable $t) { show($t); } }
try { var_dump(max([])); } catch (Throwable $t) { show($t); }
try { var_dump(max([], 1)); } catch (Throwable $t) { show($t); }
try { var_dump(min([])); } catch (Throwable $t) { show($t); }
try { var_dump(min(5)); } catch (Throwable $t) { show($t); }
try { var_dump(max("abc")); } catch (Throwable $t) { show($t); }
foreach (["INT", "resource", "Resource", "nope", "", "integer", "unknown type"] as $ty) { $v = 1; try { var_dump(settype($v, $ty)); } catch (Throwable $t) { show($t); } var_dump($v); }
foreach ([2, -1, 3, "1", true] as $m) { try { var_dump(count([1, [2]], $m)); } catch (Throwable $t) { show($t); } }
foreach ([['%s %s', 1], ['%s %z'], ['%z %s'], ['%s'], ['%d %d %d', 1], ['%s %d', 'a', 2]] as $a) {
  try { var_dump(count($a) == 1 ? sprintf($a[0]) : (count($a) == 2 ? sprintf($a[0], $a[1]) : sprintf($a[0], $a[1], $a[2]))); } catch (Throwable $t) { show($t); }
  try { count($a) == 1 ? printf($a[0]) : (count($a) == 2 ? printf($a[0], $a[1]) : printf($a[0], $a[1], $a[2])); echo "\n"; } catch (Throwable $t) { show($t); }
}
var_dump(json_last_error());
var_dump(json_encode(NAN));
var_dump(json_last_error());
try { json_encode(NAN, JSON_THROW_ON_ERROR); } catch (Throwable $t) { show($t); var_dump($t->getPrevious()); }
var_dump(json_last_error());
var_dump(json_encode("ok", JSON_THROW_ON_ERROR));
var_dump(json_last_error());
try { var_dump(json_encode([NAN], JSON_THROW_ON_ERROR | JSON_PARTIAL_OUTPUT_ON_ERROR)); } catch (Throwable $t) { show($t); }
var_dump(json_last_error());
try { json_encode([[1]], JSON_THROW_ON_ERROR, 1); } catch (Throwable $t) { show($t); }
try { json_encode("\xff", JSON_THROW_ON_ERROR); } catch (Throwable $t) { show($t); }
try { json_encode([1], JSON_THROW_ON_ERROR, 0); } catch (Throwable $t) { show($t); }
try { json_encode(1, 0, PHP_INT_MAX); } catch (Throwable $t) { show($t); }
try { json_encode(1, JSON_THROW_ON_ERROR, -2147483649); } catch (Throwable $t) { show($t); }
json_encode("\xff"); var_dump(json_last_error());
try { json_encode(NAN, JSON_THROW_ON_ERROR); } catch (JsonException $e) { var_dump(json_last_error(), $e->getCode()); }
json_encode(1); var_dump(json_last_error());
try { json_encode(NAN, JSON_THROW_ON_ERROR); } catch (JsonException $e) { var_dump(json_last_error(), json_last_error_msg()); }
try { json_encode(["a" => [NAN]], JSON_THROW_ON_ERROR | JSON_PRETTY_PRINT); } catch (Exception $e) { echo get_class($e), " ", $e->getMessage(), " ", $e->getCode(), "\n"; }
try { get_class_methods("NoSuchClass"); } catch (Throwable $t) { show($t); }
try { get_parent_class("NoSuchClass"); } catch (Throwable $t) { show($t); }
try { var_dump(constant("NO_SUCH_CONSTANT")); } catch (Throwable $t) { show($t); }
try { var_dump(constant("stdClass::NOPE")); } catch (Throwable $t) { show($t); }
try { get_class(); } catch (Throwable $t) { show($t); }
function inside() { return get_class(); }
try { inside(); } catch (Throwable $t) { show($t); }
echo "end\n";
