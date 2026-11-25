<?php
echo "before\n";
class B extends A // refused here
{
}
final class A {}
echo "after\n";
