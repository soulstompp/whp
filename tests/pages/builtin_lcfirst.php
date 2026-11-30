<?php
function v($x) { return var_export($x, true); }
echo "1: ", v(lcfirst("ABC")), " ", v(lcfirst("aBC")), " ", v(lcfirst("")), " ", v(lcfirst("1ABC")), " ", v(lcfirst(" ABC")), " ", v(lcfirst("A")), "\n";
echo "2: ", v(lcfirst("\xc3\x89T\xc3\x89")), " ", v(lcfirst("Hello World")), " ", v(lcfirst(1e100)), " ", v(lcfirst(INF)), "\n";
