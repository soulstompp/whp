<?php
echo "before\n";
trait T1 {
    const K = 'a';
}
trait T2 {
    use T1;
    final const K = 'a';
}
