<?php
echo "before\n";
abstract class A { abstract function m(); }
final
class
C
extends A
{
}
echo "after\n";
