<?php
class C { public int $i = 0; public float $f = 0.0; public string $s = ""; public ?int $n = null; public bool $b = false; public array $a = []; }
function show($v) { var_dump($v); }
$o = new C;
$r = &$o->i;
echo "1: "; var_dump($r = "5");
echo "2: "; var_dump($o->i);
echo "3: "; $x = ($r = "7") . "|"; var_dump($x);
echo "4: "; var_dump($r += "3");
echo "5: "; var_dump($r .= "1");
echo "6: "; var_dump($r *= 1.0);
echo "7: "; var_dump($r++, $r, ++$r, $r--, --$r);
echo "8: "; show($r = true);
echo "9: "; $q = &$o->n; var_dump($q ??= "12"); var_dump($q ??= "13");
echo "10: "; [$r, $q] = ["21", "22"]; var_dump($o->i, $o->n);
echo "11: "; $k = "k"; [$k => $r] = ["k" => "31"]; var_dump($r);
$fr = &$o->f;
echo "12: "; var_dump($fr = 3, $fr = "2.5", $fr += 1, $fr = false);
$sr = &$o->s;
echo "13: "; var_dump($sr = 15, $sr = 1.5, $sr .= 2, $sr = true);
$br = &$o->b;
echo "14: "; var_dump($br = 1, $br = "0", $br = "a", $br = 0.0);
echo "15: "; $arr = [0]; $arr[0] = &$o->i; var_dump($arr[0] = "41", $arr[0] += "1", $arr[0]++, $o->i);
echo "16: "; $h = new stdClass; $h->p = &$o->i; var_dump($h->p = "51", $h->p .= "2", $o->i);
echo "17: "; function bump(&$v) { return $v = "61"; } var_dump(bump($o->i), $o->i);
echo "18: "; $z = $r = $q = "71"; var_dump($z, $r, $q);
echo "19: "; var_dump(strlen($r = "8"), $r);

