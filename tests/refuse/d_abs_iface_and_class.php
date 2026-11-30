<?php
echo "before\n";
interface I { function i(); }
abstract class A { abstract function a(); }
class C extends A implements I // refused here
{
}
echo "after\n";
