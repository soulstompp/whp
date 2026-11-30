<?php
echo "before\n";
interface I {
    const string K = 'a';
}
class C implements I {
    const K = 'b';
}
echo "after\n";
