<?php
// Milestone 3: the oracle's `round_rule` cases, probes/oracle-m3/round_rule.php, each as whp runs it.
echo '5.015, 2: ';
var_dump(round(5.015, 2));
echo '1.4999999999999998, 0: ';
var_dump(round(1.4999999999999998, 0));
echo '0.15, 1: ';
var_dump(round(0.15, 1));
echo '0.35, 1: ';
var_dump(round(0.35, 1));
echo '123.4500000000001, 2: ';
var_dump(round(123.4500000000001, 2));
echo '123.44999999999999, 2: ';
var_dump(round(123.44999999999999, 2));
echo '9.995, 2: ';
var_dump(round(9.995, 2));
echo '0.045, 2: ';
var_dump(round(0.045, 2));
echo '1.0E-20, 20: ';
var_dump(round(1.0E-20, 20));
echo '2.5E-20, 20: ';
var_dump(round(2.5E-20, 20));
echo '1.5e-300, 300: ';
var_dump(round(1.5e-300, 300));
echo '0.5000000000000001, 0: ';
var_dump(round(0.5000000000000001, 0));
