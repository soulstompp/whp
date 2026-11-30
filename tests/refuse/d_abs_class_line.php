<?php
echo "before\n";
abstract class A { abstract function m(); }
final
class // refused here
C
extends A
{
}
echo "after\n";
