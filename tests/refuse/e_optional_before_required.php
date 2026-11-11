<?php
class A { function __construct($a = 1, $b) { echo $a, $b, "\n"; } } // refused here
new A(5, 6);
