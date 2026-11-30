<?php
echo "before\n";
interface I {}
class C extends A implements I { function m() {} }
class A { final function m() {} }
echo "after\n";
