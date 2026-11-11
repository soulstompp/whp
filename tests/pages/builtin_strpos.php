<?php
function v($x) { return var_export($x, true); }
echo "1: ", v(strpos("abcabc", "b")), " ", v(strpos("abcabc", "d")), " ", v(strpos("abcabc", "c", 3)), " ", v(strpos("abcabc", "a", 1)), " ", v(strpos("abc", "abc")), " ", v(strpos("abc", "abcd")), "\n";
echo "2: ", v(strpos("abcabc", "b", -2)), " ", v(strpos("abcabc", "b", -5)), " ", v(strpos("abcabc", "a", -6)), " ", v(strpos("abc", "c", 3)), " ", v(strpos("abc", "", 3)), "\n";
echo "3: ", v(strpos("abc", "")), " ", v(strpos("abc", "", 1)), " ", v(strpos("abc", "", -1)), " ", v(strpos("", "")), " ", v(strpos("", "a")), "\n";
echo "4: ", v(strpos("aaa", "aa")), " ", v(strpos("aaa", "aa", 1)), " ", v(strpos("a\0b", "\0")), " ", v(strpos("h\xc3\xa9llo", "l")), " ", v(strpos("abc", "B")), "\n";
echo "5: ", v(strpos(12345, 3)), " ", v(strpos(1.5, ".")), " ", v(strpos("abc", "b", "1")), " ", v(strpos("abc", "c", true)), " ", v(strpos("a1", 1)), "\n";
