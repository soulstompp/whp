<?php
function v($x) { return var_export($x, true); }
echo "1: ", v(strtoupper("abc")), " ", v(strtoupper("AbC")), " ", v(strtoupper("")), " ", v(strtoupper("a1-b_2!z")), "\n";
echo "2: ", v(strtoupper("h\xc3\xa9llo")), " ", v(strtoupper("\xe0\xff")), " ", v(strtoupper("stra\xc3\x9fe")), "\n";
echo "3: ", v(strtoupper(123)), " ", v(strtoupper(1.5e3)), " ", v(strtoupper(1e100)), " ", v(strtoupper(true)), " ", v(strtoupper(false)), " ", v(strtoupper(-0.0)), "\n";
echo "4: ", v(strtoupper("a\0b")), " ", v(strlen(strtoupper("a\0b"))), " ", v(strtoupper("`az{")), " ", v(strtoupper("@AZ[")), "\n";
echo "5: ", v(strtoupper(INF)), " ", v(strtoupper(PHP_INT_MIN)), "\n";
echo "6: ", v(strtoupper("i\xc4\xb1")), " ", v(strtoupper("\x7f\x80")), " ", v(strtoupper("1e3")), " ", v(strtoupper("0x1a")), "\n";
