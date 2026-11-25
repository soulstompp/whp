<?php
class A { private function __clone() {} }
$b = clone new A; // refused here
