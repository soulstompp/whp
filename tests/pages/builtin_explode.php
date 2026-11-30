<?php
function s($x) { if (gettype($x) === 'array') { $o = []; foreach ($x as $k => $y) { $o[] = var_export($k, true) . "=>" . s($y); } return "[" . implode(",", $o) . "]"; } return var_export($x, true); }
echo "1: ", s(explode(",", "a,b,c")), " ", s(explode(",", "abc")), " ", s(explode(",", "")), " ", s(explode(",", ",")), "\n";
echo "2: ", s(explode(",", ",a,,b,")), " ", s(explode(", ", "a, b,c")), " ", s(explode("ab", "xabyabz")), " ", s(explode("aa", "aaa")), "\n";
echo "3: ", s(explode(",", "a,b,c", 2)), " ", s(explode(",", "a,b,c", 1)), " ", s(explode(",", "a,b,c", 0)), " ", s(explode(",", "a,b,c", 3)), " ", s(explode(",", "a,b,c", 10)), "\n";
echo "4: ", s(explode(",", "a,b,c", -1)), " ", s(explode(",", "a,b,c", -2)), " ", s(explode(",", "a,b,c", -3)), " ", s(explode(",", "a,b,c", -10)), "\n";
echo "5: ", s(explode(",", "abc", -1)), " ", s(explode(",", "", -1)), " ", s(explode(",", "", 0)), " ", s(explode(",", "abc", 0)), "\n";
echo "6: ", s(explode(",", "a,b", PHP_INT_MIN)), " ", s(explode(",", "a,b", PHP_INT_MAX)), "\n";
echo "7: ", s(explode("1", 21314)), " ", s(explode(".", 1.5)), " ", s(explode(0, "10203")), " ", s(explode(",", true)), "\n";
echo "8: ", s(explode("\0", "a\0b")), " ", s(explode("abcd", "abc")), " ", s(explode("abc", "abc")), " ", s(explode(" ", "  a  ")), "\n";
echo "9: ", s(explode(",", "a,b", "2")), "\n";
echo "10: ", s(explode("\xc3\xa9", "a\xc3\xa9b")), " ", s(explode("\xa9", "a\xc3\xa9b")), "\n";
