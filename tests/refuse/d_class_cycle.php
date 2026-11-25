<?php
echo "before\n";
class A extends B // refused here
{
}
class B extends A
{
}
echo "after\n";
