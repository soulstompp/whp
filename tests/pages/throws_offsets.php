<?php
// What PHP throws for offsets, caught: a string's, a scalar's, an array's keys, the next key.
class A {}
function e($e) { echo get_class($e), ": ", $e->getMessage(), " @", $e->getLine(), "\n"; }
try { $a = []; $a++; var_dump($a); } catch (Throwable $e) { e($e); }
try { $a = []; $a--; var_dump($a); } catch (Throwable $e) { e($e); }
try { $a = []; var_dump(++$a); } catch (Throwable $e) { e($e); }
try { $a = []; var_dump(--$a); } catch (Throwable $e) { e($e); }
try { $a = new A; $a++; var_dump($a); } catch (Throwable $e) { e($e); }
try { $a = new A; --$a; var_dump($a); } catch (Throwable $e) { e($e); }
try { $a = ['k' => []]; $a['k']--; var_dump($a); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $s[0]--; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; --$s[0]; var_dump($s); } catch (Throwable $e) { e($e); }
try { $i = 5; $i[0] = 1; var_dump($i); } catch (Throwable $e) { e($e); }
try { $i = 5.5; $i[0] = 1; var_dump($i); } catch (Throwable $e) { e($e); }
try { $i = true; $i[0] = 1; var_dump($i); } catch (Throwable $e) { e($e); }
try { $i = 5; $i[] = 1; var_dump($i); } catch (Throwable $e) { e($e); }
try { $i = 5; $i[0][1] = 1; var_dump($i); } catch (Throwable $e) { e($e); }
try { $i = 5; $r = &$i[0]; var_dump($i); } catch (Throwable $e) { e($e); }
try { $i = 5; unset($i[0]); var_dump($i); } catch (Throwable $e) { e($e); }
try { $i = 5.5; unset($i[0]); var_dump($i); } catch (Throwable $e) { e($e); }
try { $i = null; unset($i[0]); var_dump($i); } catch (Throwable $e) { e($e); }
try { $s = "abc"; unset($s[0][1]); var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $s[0] = ""; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $s[] = "x"; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $s[0][0] = "x"; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $s[0] .= "x"; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $s[0] ??= "x"; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $s['x'] ??= "x"; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $r = &$s[0]; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $s["x"] = "y"; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $s[new A] = "y"; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; var_dump($s["x"]); } catch (Throwable $e) { e($e); }
try { $s = "abc"; var_dump($s[[]]); } catch (Throwable $e) { e($e); }
try { $s = "abc"; var_dump($s[new A]); } catch (Throwable $e) { e($e); }
try { $s = "abc"; var_dump(isset($s[[]])); } catch (Throwable $e) { e($e); }
try { $a = []; var_dump($a[[]]); } catch (Throwable $e) { e($e); }
try { $a = []; var_dump($a[new A]); } catch (Throwable $e) { e($e); }
try { $a = []; $a[[]] = 1; var_dump($a); } catch (Throwable $e) { e($e); }
try { $a = []; var_dump(isset($a[[]])); } catch (Throwable $e) { e($e); }
try { $a = []; var_dump(isset($a[new A])); } catch (Throwable $e) { e($e); }
try { $a = []; var_dump(empty($a[[]])); } catch (Throwable $e) { e($e); }
try { $a = []; var_dump($a[[]] ?? 'd'); } catch (Throwable $e) { e($e); }
try { $a = []; unset($a[[]]); var_dump($a); } catch (Throwable $e) { e($e); }
try { $a = []; unset($a[new A]); var_dump($a); } catch (Throwable $e) { e($e); }
try { $a = []; $a[[]] .= 'x'; var_dump($a); } catch (Throwable $e) { e($e); }
try { $a = []; $a[[]]++; var_dump($a); } catch (Throwable $e) { e($e); }
try { $a = []; $r = &$a[[]]; var_dump($a); } catch (Throwable $e) { e($e); }
try { var_dump([new A => 1]); } catch (Throwable $e) { e($e); }
try { $k = []; var_dump([$k => 1]); } catch (Throwable $e) { e($e); }
try { [[] => $x] = [1]; var_dump($x); } catch (Throwable $e) { e($e); }
try { $a = [PHP_INT_MAX => 1]; $a[] = 2; var_dump($a); } catch (Throwable $e) { e($e); }
try { $a = [PHP_INT_MAX => 1]; $r = &$a[]; var_dump($a); } catch (Throwable $e) { e($e); }
try { var_dump([PHP_INT_MAX => 1, 2]); } catch (Throwable $e) { e($e); }
try { $a = [PHP_INT_MAX => 1]; array_push($a, 2); var_dump($a); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $s['x'][0] = 1; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $s[[]][0] = 1; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $s[9][0] = 1; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $s[0][] = 1; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $r = &$s[0][1]; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $r = &$s['x']; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $r = &$s[]; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $s[0][1] .= 'x'; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $s[] .= 'x'; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $s[9] .= 'x'; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $s['x']++; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $s[0][1]++; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $s[]++; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; $s[9]++; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; unset($s['x']); var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; unset($s['x'][0]); var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = "abc"; unset($s[[]]); var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = ""; $s[0] = 'x'; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = ""; $s[] = 'x'; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = ""; $s['k'] = 'x'; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = ""; $s['k'][0] = 'x'; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = ""; $s[0] .= 'x'; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = ""; $s[0]++; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = ""; $r = &$s[0]; var_dump($s); } catch (Throwable $e) { e($e); }
try { $s = ""; unset($s[0]); var_dump($s); } catch (Throwable $e) { e($e); }
try { $a = ['k' => 'abc']; $a['k'][0][0] = 'x'; var_dump($a); } catch (Throwable $e) { e($e); }
try { $a = ['k' => 'abc']; $a['k']['z'] = 'x'; var_dump($a); } catch (Throwable $e) { e($e); }
try { $a = ['k' => 'abc']; $r = &$a['k'][0]; var_dump($a); } catch (Throwable $e) { e($e); }
try { $a = ['k' => 'abc']; unset($a['k'][0]); var_dump($a); } catch (Throwable $e) { e($e); }
try { $i = 5; $i['k'][0] = 1; } catch (Throwable $e) { e($e); }
try { $i = 5; $i[] = 1; } catch (Throwable $e) { e($e); }
try { $i = 5; $r = &$i[]; } catch (Throwable $e) { e($e); }
try { $i = 5; $i[] .= 1; } catch (Throwable $e) { e($e); }
try { $i = 5; $i[]++; } catch (Throwable $e) { e($e); }
try { $i = 5; $i[0] .= 1; } catch (Throwable $e) { e($e); }
try { $i = 5; unset($i[0][1]); } catch (Throwable $e) { e($e); }
try { $i = 5.5; $i[0] = 1; } catch (Throwable $e) { e($e); }
try { $i = true; $r = &$i[0]; } catch (Throwable $e) { e($e); }
try { $i = null; $r = &$i[0]; var_dump($i); } catch (Throwable $e) { e($e); }
try { $i = 5; [$i[0]] = [1]; } catch (Throwable $e) { e($e); }
try { $i = 5; [, $i[0]] = [1, 2]; } catch (Throwable $e) { e($e); }
try { $i = 5; $i[0] ??= 1; } catch (Throwable $e) { e($e); }
try { $i = 5; $i[0][1] ??= 1; } catch (Throwable $e) { e($e); }
try { $a = [5]; $a[0][1] = 1; } catch (Throwable $e) { e($e); }
try { $a = [5]; $r = &$a[0][1]; } catch (Throwable $e) { e($e); }
try { $a = [true]; $a[0][1] = 1; } catch (Throwable $e) { e($e); }
try { $t = [PHP_INT_MAX => 0]; array_push($t, 5); } catch (Error $t) { e($t); echo $t->getTraceAsString(), "\n"; }
try { var_dump(array_fill(PHP_INT_MAX, 2, 0)); } catch (Error $t) { e($t); echo $t->getTraceAsString(), "\n"; }
try { $l = [PHP_INT_MAX => 1, 2]; } catch (Error $t) { e($t); }
try { [[] => $x] = [1]; } catch (TypeError $t) { e($t); }
try { $k = new A; [$k => $x] = [1]; } catch (TypeError $t) { e($t); }
try { $s = "ab"; [&$x] = $s; } catch (Error $t) { e($t); }
try { $i = 5; [&$x] = $i; } catch (Error $t) { e($t); }
try { $rows = [[1], 5]; foreach ($rows as [&$x]) { echo $x, "\n"; } } catch (Error $t) { e($t); }
function r(&$x) {} 
try { $s = "ab"; r($s[0]); } catch (Error $t) { e($t); }
echo "end\n";
