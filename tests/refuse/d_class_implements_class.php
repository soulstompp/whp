<?php
echo "before\n";
class A {}
class C implements A // refused here
{
}
echo "after\n";
