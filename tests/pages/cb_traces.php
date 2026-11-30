<?php
function t($label, $f) { try { $f(); } catch (Throwable $e) { echo $label, ": ", get_class($e), ": ", $e->getMessage(), "\n", $e->getTraceAsString(), "\n"; } }
function boom($x) { throw new RuntimeException("boom $x"); }
t("1", fn() => array_map('boom', [7]));
t("2", fn() => array_map(fn($x) => boom($x), ['k' => 8]));
t("3", fn() => array_filter([1, 2], fn($v) => $v > 1 ? boom($v) : true));
t("4", fn() => array_reduce([1, 2], fn($c, $x) => $x == 2 ? boom($c) : $c + $x, 10));
t("5", function () { $a = [1, 2]; array_walk($a, function (&$v, $k) { if ($k == 1) boom($v); }); });
t("6", fn() => preg_replace_callback('/b/', fn($m) => boom($m[0]), 'abc'));
t("7", fn() => array_map('strlen', [[1]]));
t("8", fn() => array_map(fn(int $x) => $x, ['a']));
t("9", fn() => array_map(fn($x, $y) => $x, [1, 2]));
t("10", fn() => array_map('nope', [1]));
t("11", fn() => array_filter('s'));
t("12", fn() => usort($x, 'nope'));
t("13", fn() => array_map(fn($x) => array_map(fn($y) => boom($y), [$x]), [9]));
class It implements Iterator { private $i = 0; function current(): mixed { if ($this->i == 1) throw new Exception("current"); return $this->i; } function key(): mixed { return $this->i; } function next(): void { $this->i++; } function rewind(): void { $this->i = 0; } function valid(): bool { return $this->i < 3; } }
t("14", fn() => iterator_to_array(new It));
t("15", fn() => iterator_to_array(new It, false));
function h() { yield 1; throw new Exception("gen"); }
t("16", fn() => iterator_count(h()));
function inner() { yield 1; throw new Exception("inner"); }
function outer() { yield 0; yield from inner(); }
t("17", fn() => iterator_to_array(outer(), false));
t("18", fn() => array_map(null, [1], 'x'));
t("19", fn() => array_walk_recursive($y, fn($v) => 1));
t("20", fn() => array_reduce([1], fn($c, $x, $z) => 1));
class Cmp { static function boom($a, $b) { throw new LogicException("cmp"); } }
t("21", fn() => usort($z, 'Cmp::boom'));
t("22", fn() => register_shutdown_function('nope'));
t("23", fn() => set_exception_handler([new It, 'nope']));
