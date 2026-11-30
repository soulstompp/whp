<?php
function up($m) { return strtoupper($m[0]); }
echo "1: ", preg_replace_callback('/b/', 'up', 'abcabc'), "\n";
echo "2: ", preg_replace_callback('/(\w)(\d)/', fn($m) => $m[2] . $m[1], 'a1 b2 c3'), "\n";
echo "3: ", preg_replace_callback('/(?<word>[a-z]+)/', fn($m) => '[' . $m['word'] . ':' . count($m) . ']', 'hi there'), "\n";
echo "4: ", preg_replace_callback('/x/', 'up', 'xxxx', 2), "\n";
echo "5: "; $n = -1; echo preg_replace_callback('/o/', fn($m) => '0', 'foo boo', -1, $n), " ", $n, "\n";
echo "6: "; $n = -1; echo preg_replace_callback('/z/', fn($m) => '!', 'foo', -1, $n), " ", $n, "\n";
echo "7: ", preg_replace_callback('/a(b)?c/', fn($m) => json_encode($m), 'ac abc'), "\n";
echo "8: ", preg_replace_callback('/a(b)?c/', fn($m) => json_encode($m), 'ac abc', -1, $c, PREG_UNMATCHED_AS_NULL), "\n";
echo "9: ", preg_replace_callback('/b+/', fn($m) => json_encode($m), 'abbc', -1, $c, PREG_OFFSET_CAPTURE), "\n";
echo "10: "; $seen = []; preg_replace_callback('/\d/', function ($m) use (&$seen) { $seen[] = $m[0]; return ''; }, 'a1b2c3'); echo implode(",", $seen), "\n";
echo "11: ", preg_replace_callback('/\d+/', fn($m) => $m[0] * 2, 'x10 y5'), "\n";
echo "12: ", preg_replace_callback_array(['/a/' => fn($m) => 'b', '/b/' => fn($m) => 'c'], 'aabb'), "\n";
echo "13: "; $n = 0; echo preg_replace_callback_array(['/\d/' => fn($m) => '#', '/[a-z]/' => 'up'], 'a1b2', -1, $n), " ", $n, "\n";
echo "14: ", preg_replace_callback_array(['/q/' => 'up'], 'abc'), "\n";
echo "15: ", preg_replace_callback('/./', fn($m) => '', ''), "|\n";
echo "16: ", preg_replace_callback('/(.)/', function ($m) { static $i = 0; return $m[1] . ++$i; }, 'abc'), "\n";
echo "17: ", preg_replace_callback('/\s+/', fn($m) => ' ', "a \t b\n\nc"), "\n";
echo "18: ", preg_replace_callback('/(a)(b)?/', fn($m) => count($m), 'ab a'), "\n";
echo "19: ", preg_replace_callback_array(['/x/' => fn($m) => 'y'], 'xx', 1), "\n";
class Wrap { function f($m) { return '<' . $m[0] . '>'; } }
echo "20: ", preg_replace_callback('/b/', [new Wrap, 'f'], 'abc'), "\n";
