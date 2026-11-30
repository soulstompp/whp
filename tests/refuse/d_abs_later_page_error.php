<?php
echo "before\n";
abstract class A { abstract function m(); }
class C extends A
{
}
class D extends Missing {}
echo "after\n";
