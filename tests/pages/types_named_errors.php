<?php
// What PHP throws for named arguments and spreads, and the traces of calls given them
function v(...$xs) { return $xs; }
class N {}
echo "1: "; try { var_dump(new N(a: 1)); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "2: "; try { var_dump(new stdClass(...[1, 'a' => 2])); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "3: "; try { var_dump(v(x: 1, x: 2)); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "4: "; try { var_dump(v(...['x' => 1], ...['x' => 2])); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "5: "; try { var_dump(array_keys([1, 2], strict: true)); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "6: "; try { var_dump(v(xs: 1)); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "7: "; try { var_dump(func_num_args()); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
function fv(...$xs) { return func_num_args(); }
echo "8: "; var_dump(fv(1, 2, k: 3));
echo "9: "; try { var_dump(v(...[1, 'a' => 2, 3])); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "10: "; try { var_dump(str_repeat(...['string' => 'a'], ...['string' => 'b'])); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
function tv(int ...$xs) { throw new Exception("x"); }
echo "11: "; try { tv("1", k: "2"); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
function td($a = 5, $b = 6) { throw new Exception("x"); }
echo "13: "; try { td(b: 1); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
echo "14: "; try { var_dump(htmlspecialchars("a", double_encode: [])); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n", $e->getTraceAsString(), "\n"; }
echo "15: "; try { var_dump(str_repeat(times: 2)); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n", $e->getTraceAsString(), "\n"; }
echo "16: "; try { var_dump(strlen(...[], string: "ab")); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
function r(&$x) { $x = 9; }
function f3($a, $b, $c) { return func_num_args(); }
echo "19: "; try { var_dump(f3(1, c: 3)); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "20: "; try { var_dump(v(1, ...[2], ...[3])); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
function p($s) { echo "[$s]"; return $s; }
function g(int $a, int $b = 7) { return [$a, $b]; }
function two(int $a, int $b) { return [$a, $b]; }
function n() { return func_num_args(); }
function nn($a = 1, $b = 2, $c = 3) { return func_num_args(); }
echo "1: "; try { var_dump(g(a: p(1), c: p(2))); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "2: "; try { var_dump(g(p(1), a: p(2), b: p(3))); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "3: "; try { var_dump(two(b: "x")); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "4: "; try { var_dump(two(b: p("x"), a: p("y"))); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "5: "; var_dump(nn(c: 1)); var_dump(nn(b: 1)); var_dump(nn(1, c: 5)); var_dump(nn(a: 1));
echo "6: "; try { var_dump(g(b: p(1), b: p(2))); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "7: "; var_dump(g(...[1, 2])); var_dump(g(...['b' => 2, 'a' => 1])); var_dump(g(1, ...['b' => 3]));
echo "9: "; try { var_dump(g(...5)); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "10: "; try { var_dump(g(...null)); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "11: "; try { var_dump(g(...[1], ...['a' => 3])); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "12: "; try { var_dump(g(...['c' => 3, 'a' => 1])); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "13: "; try { var_dump(g(...[5 => 1, 9 => 2])); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "14: "; try { var_dump(g(...[p(1)], a: p(2))); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "15: "; try { var_dump(n(...[1,2,3])); var_dump(n(...[])); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "17: "; try { var_dump(g(a: "x", b: "y")); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "18: "; try { var_dump(two(b: "y")); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
