<?php
function f(&$x) {}
echo "a\n";
f($y = 3);
echo "b\n";
