<?php
echo "before\n";
class C extends B // refused here
{
}
class B extends A
{
}
class A
{
}
echo "after\n";
