<?php
echo "before\n";
abstract class A
{
    abstract function a();
    abstract function b();
    abstract function c();
    abstract function d();
}
class C extends A // refused here
{
}
echo "after\n";
