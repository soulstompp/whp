<?php
echo "before\n";
abstract class A { abstract function m(); }
final
class
C
extends A
{
    function m() {}
}
echo "after\n";
