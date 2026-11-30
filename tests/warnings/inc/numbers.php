<?php
// Every place PHP warns of or deprecates a number it converts, each going on with PHP's value.
$f = 1.5; $big = 1e20; $nan = NAN; $inf = INF; $neg = -1e19;
echo "leading +: ", "5 apples" + 1, "\n";
echo "leading float: "; var_dump("1.5abc" + 1);
echo "leading -: ", -"3 apples", "\n";
echo "leading *: ", "3 apples" * 2, "\n";
echo "leading |: ", "12abc" | 1, "\n";
echo "leading %: ", "7x" % 4, "\n";
echo "leading array_sum: ", array_sum(["3x", 1]), "\n";
echo "leading +=: "; $l = "4 apples"; $l += 1; var_dump($l);
echo "fraction |: ", $f | 0, "\n";
echo "fraction ~: ", ~$f, "\n";
echo "fraction %: ", 7 % 2.9, "\n";
echo "fraction <<: ", $f << 1, "\n";
echo "fraction-string %: ", "1.5" % 2, "\n";
echo "fraction-string &: ", "1.5abc" & 1, "\n";
echo "big-string |: ", "9999999999999999999" | 0, "\n";
echo "exp-string |: ", "-1e100" | 0, "\n";
echo "nan |: ", $nan | 0, "\n";
echo "inf |: ", $inf | 0, "\n";
echo "big >>: ", $big >> 1, "\n";
echo "neg |: ", $neg | 0, "\n";
echo "(int) big: ", (int) $big, "\n";
echo "(int) nan: ", (int) $nan, "\n";
echo "(int) inf: ", (int) $inf, "\n";
echo "(int) -1e19: ", (int) $neg, "\n";
echo "intval: ", intval($big), "\n";
$s = $big; settype($s, "int"); echo "settype: ", $s, "\n";
echo "(bool) nan: "; var_dump((bool) $nan);
echo "if nan: ", $nan ? "yes" : "no", "\n";
echo "! nan: "; var_dump(!$nan);
echo "&& nan: "; var_dump($nan && true);
echo "boolval: "; var_dump(boolval($nan));
echo "echo nan: ", $nan, "\n";
echo "interpolated nan: $nan\n";
echo "joined nan: " . $nan . "\n";
echo "(string) nan: ", (string) $nan, "\n";
echo "strval nan: ", strval($nan), "\n";
echo "strlen nan: ", strlen($nan), "\n";
echo "sprintf nan: ", sprintf("%s", $nan), "\n";
echo "print_r nan: "; print_r($nan); echo "\n";
echo "var_dump nan: "; var_dump($nan);
echo "compared nan: "; var_dump($nan == true, $nan == 1.0);
echo "chr: ", chr(65.5), "\n";
echo "str_repeat: ", str_repeat("ab", $f), "\n";
echo "str_repeat string: ", str_repeat("ab", "2.5"), "\n";
echo "key fraction: "; var_dump([1, 2][$f]);
echo "key big: "; $k = []; $k[$big] = 'x'; var_dump($k);
echo "key nan: "; $k = []; $k[$nan] = 'x'; var_dump($k);
echo "key inf: "; $k = [$inf => 'y']; var_dump($k);
echo "isset fraction: "; var_dump(isset($k[$f]));
echo "array_key_exists fraction: "; var_dump(array_key_exists($f, [1, 2]));
echo "pow: "; var_dump(0 ** -1, pow(0, -1));
function typed_int(int $x) { return $x; }
function typed_string(string $x) { return $x; }
function typed_bool(bool $x) { return $x; }
function returns_int(): int { return 2.5; }
echo "param int: ", typed_int(1.5), "\n";
echo "param int string: ", typed_int("1.5"), "\n";
echo "param string: ", typed_string($nan), "\n";
echo "param bool: "; var_dump(typed_bool($nan));
echo "return int: ", returns_int(), "\n";
class Typed { public int $p = 0; public $q = "a"; }
$o = new Typed; $o->p = 3.5; echo "property int: ", $o->p, "\n";
$i = 1.5; $i |= 1; echo "compound |=: ", $i, "\n";
$a = ['k' => 1.5]; $a['k'] %= 1; echo "compound element: ", $a['k'], "\n";
$s = "a"; $s++; echo "++ text: $s\n";
$s = "Az"; ++$s; echo "++ carry: $s\n";
$s = "zz"; echo "post ++: ", $s++, " ", $s, "\n";
$s = "a9z"; $s++; echo "++ mixed: $s\n";
$s = "a_z"; $s++; echo "++ stops: $s\n";
$s = ""; $s++; echo "++ empty: "; var_dump($s);
$s = "a"; $s--; echo "-- text: $s\n";
$s = ""; $s--; echo "-- empty: "; var_dump($s);
$n = null; $n--; echo "-- null: "; var_dump($n);
$b = true; $b++; echo "++ true: "; var_dump($b);
$b = false; $b--; echo "-- false: "; var_dump($b);
$a = ['k' => 'b']; $a['k']++; echo "++ element: ", $a['k'], "\n";
$a = []; $a['k']--; echo "-- missing: "; var_dump($a);
$u--; echo "-- unset: "; var_dump($u);
$m = "dd"; $$m--; echo "-- named: "; var_dump($dd);
$o->q++; echo "++ property: ", $o->q, "\n";
function st() { static $z = "y"; $z++; return $z; }
echo "++ static: ", st(), st(), "\n";
echo "exit next\n";
