<?php
echo "before\n";
class A {}
interface J extends A // refused here
{
}
echo "after\n";
