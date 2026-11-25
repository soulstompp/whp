<?php
enum E: int { case A = 1; }
var_dump(E::A == 1);
var_dump(E::A < 2);
echo "after\n";
