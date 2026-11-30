<?php
function v($x) { return var_export($x, true); }
echo "1: ", v(strtolower("ABC")), " ", v(strtolower("aBc")), " ", v(strtolower("")), " ", v(strtolower("A1-B_2!Z")), " ", v(strtolower("@AZ[`az{")), "\n";
echo "2: ", v(strtolower("H\xc3\x89LLO")), " ", v(strtolower("\xc0\xde")), " ", v(strtolower("\xc4\xb0I")), "\n";
echo "3: ", v(strtolower(123)), " ", v(strtolower(1e100)), " ", v(strtolower(true)), " ", v(strtolower(INF)), " ", v(strtolower("1E3")), " ", v(strtolower("0X1A")), "\n";
