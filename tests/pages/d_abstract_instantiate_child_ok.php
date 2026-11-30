<?php
echo "before\n";
abstract class A
{
}
class B extends A
{
}
echo get_class(new B), "\n";
echo "after\n";
