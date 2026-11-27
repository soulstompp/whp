<?php
// Spreads of arrays, by position and by name
function v(...$xs) { return $xs; }
function g(int $a, int $b = 7) { return [$a, $b]; }
function h(int $a, $b, int $c = 1) { return 1; }
function nn($a = 1, $b = 2, $c = 3) { return func_num_args(); }
echo "1: "; try { var_dump(v(...['x' => 1], ...[2])); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "2: "; try { var_dump(g(...['a' => 2], ...[1])); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "3: "; try { var_dump(h("x", c: 1)); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "4: "; try { var_dump(h("x", c: "y")); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "5: "; try { var_dump(nn(...['c' => 1])); var_dump(nn(...[1, 2], ...['c' => 1])); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "10: "; try { var_dump(str_repeat(...['times' => 2, 'string' => 'a'])); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "11: "; try { var_dump(strlen(...['x' => 1])); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "12: "; try { var_dump(str_pad(length: 3, string: "a")); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "13: "; try { var_dump(str_pad("a", pad_type: STR_PAD_LEFT)); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "14: "; try { var_dump(nn(1, 2, 3, ...[4])); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "15: "; try { var_dump(nn(d: 1)); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "16: "; $k = ['a' => 1]; var_dump(g(...$k, b: 4));
