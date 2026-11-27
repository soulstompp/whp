<?php
const C = "x"; class A { public int $x = C; } echo "before\n"; var_dump((new A)->x);
echo "ran\n";
