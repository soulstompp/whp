<?php
echo "before\n";
interface Nope {}
class C implements Nope
{
}
echo "after\n";
