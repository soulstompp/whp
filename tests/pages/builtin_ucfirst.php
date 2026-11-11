<?php
function v($x) { return var_export($x, true); }
echo "1: ", v(ucfirst("abc")), " ", v(ucfirst("Abc")), " ", v(ucfirst("")), " ", v(ucfirst("1abc")), " ", v(ucfirst(" abc")), " ", v(ucfirst("a")), "\n";
echo "2: ", v(ucfirst("\xc3\xa9t\xc3\xa9")), " ", v(ucfirst("hELLO wORLD")), " ", v(ucfirst("\0a")), " ", v(ucfirst(true)), " ", v(ucfirst(1.5)), "\n";
