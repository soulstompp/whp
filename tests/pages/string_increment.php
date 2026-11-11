<?php
// ++ and -- on numeric strings: the string becomes its number, stepped.
foreach (['9', '9.5', '1e2', ' 1', '1 ', "\n7\t", '-5', '+1', '00', '007', '.5', '1.', '0', '-0', '-.5e1', '1.5e3', '1e1000', '9223372036854775807', '-9223372036854775808'] as $n => $s) {
    $i = $s; $i++;
    $d = $s; $d--;
    echo $n, ": "; var_dump($i, $d);
}
$s = '9'; echo "a: "; var_dump($s++, $s);
$s = '9'; echo "b: "; var_dump(++$s, $s);
$s = '9'; echo "c: "; var_dump($s--, --$s, $s);
$a = ['k' => '41', 'f' => '2.5']; $a['k']++; --$a['f']; echo "d: "; var_dump($a);
$r = '10'; $q = &$r; $q++; echo "e: "; var_dump($r);
for ($i = '1'; $i < 4; $i++) { echo $i, " "; } echo "\n";
