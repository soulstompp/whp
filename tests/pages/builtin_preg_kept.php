<?php
// A pattern compiled once is kept for the request, by its text: each text its own pattern.
echo "-- the same text, each function\n";
for ($i = 0; $i < 3; $i++) {
    var_dump(preg_match('/(\d+)-(\d+)/', "a 12-34 b", $m), $m);
}
var_dump(preg_match_all('/(\d+)-(\d+)/', "1-2 3-4", $all), $all);
var_dump(preg_replace('/(\d+)-(\d+)/', '$2-$1', "1-2 3-4"));
var_dump(preg_split('/(\d+)-(\d+)/', "x1-2y3-4z"));
var_dump(preg_grep('/(\d+)-(\d+)/', ['1-2', 'ab', '3-4']));
var_dump(preg_filter('/(\d+)-(\d+)/', '[$0]', ['1-2', 'ab']));
var_dump(preg_replace(['/(\d+)-(\d+)/', '/(\d+)-(\d+)/'], ['$2-$1', '<$0>'], "1-2"));
echo "-- texts that differ\n";
var_dump(preg_match('/abc/', 'ABC'), preg_match('/abc/i', 'ABC'), preg_match('/abc/', 'ABC'));
var_dump(preg_match('/a.c/', "a\nc"), preg_match('/a.c/s', "a\nc"), preg_match('/a.c/', "a\nc"));
var_dump(preg_match('#a|b#', 'b'), preg_match('/a|b/', 'b'), preg_match('{a|b}', 'b'));
var_dump(preg_match('/^b$/', "a\nb"), preg_match('/^b$/m', "a\nb"), preg_match(' /^b$/m', "a\nb"));
var_dump(preg_replace('/(a)(b)?/', '[$2]', 'a'), preg_replace('/(a)(b)?/', '[$1]', 'a'));
var_dump(preg_match('/(?<x>a)/', 'a', $m), $m, preg_match('/(?<y>a)/', 'a', $m), $m);
var_dump(preg_match('/é/u', 'é'), preg_match('/é/', 'é'), preg_match('/./u', 'é', $m), $m, preg_match('/./', 'é', $m), $m);
echo "-- preg_last_error across a kept pattern\n";
var_dump(preg_match('/./u', "\xff"), preg_last_error(), preg_last_error_msg());
var_dump(preg_match('/./u', "a"), preg_last_error());
var_dump(preg_match('/./u', "\xff"), preg_last_error());
var_dump(preg_quote('a.b'), preg_last_error());
var_dump(preg_match('/x/', 'abc', $m, 0, 10), preg_last_error());
var_dump(preg_match('/x/', 'xyz'), preg_last_error());
var_dump(preg_split('/./u', "a\xff"), preg_last_error(), preg_split('/./u', "ab"), preg_last_error());
echo "-- many texts, then the first again\n";
$n = 0;
for ($i = 0; $i < 5000; $i++) {
    $n += preg_match('/^k' . $i . '$/', 'k' . $i);
    $n += preg_match('/^k' . $i . '$/', 'k' . ($i + 1));
}
var_dump($n, preg_match('/^k0$/', 'k0'), preg_match('/^k4999$/', 'k0'), preg_match('/^k4999$/', 'k4999'));
function inner($s) { return preg_match('/(\d+)-(\d+)/', $s, $m) ? $m[2] : 'none'; }
var_dump(inner('5-6'), inner('x'), preg_match('/(\d+)-(\d+)/', '7-8', $m), $m[1]);
