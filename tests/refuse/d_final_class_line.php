<?php
echo "before\n";
final class A {}
class // refused here
B
extends
A
{
}
echo "after\n";
