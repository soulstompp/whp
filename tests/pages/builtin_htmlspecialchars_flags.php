<?php
// htmlspecialchars on invalid UTF-8 where a lead byte stops a sequence short, and under its flags,
// charsets and double_encode.
$seqs = ["\xc2\xc2\xbf", "\xc2\xc2\xc2\xbf", "\xe2\xc2\xbf", "\xe2\x82\xc2\xbf", "\xf0\x9f\xc2\xbf", "\xf0\x9f\x98\xc2\xbf",
    "\xc2\xe2\x82\xac", "\xe2\xf0\x9f\x98\x80", "\xf0\xe2\x82\xac", "\xc2\xf4\x8f\xbf\xbf", "\xe0\xc2\xa0", "\xed\xc2\xa0",
    "\xc2\x7f", "\xc2\xc0\xbf", "\xc2\xc1\xbf", "\xc2\xf5\xbf", "\xc2\xff\xbf", "\xe2\x82\xe2\x82\xac", "\xc3\xc3\xa9<",
    "\xe0\x80\xc2\xa9", "\xed\xa0\xc2\xa9", "\xf4\x90\xc2\xa9", "a\xc2", "a\xe2\x82", "\xf0\x9f\x98"];
foreach ($seqs as $i => $s) {
    echo $i, ": [", htmlspecialchars($s), "] [", htmlspecialchars("a" . $s . "&b", ENT_QUOTES | ENT_IGNORE), "] [",
        htmlspecialchars($s, ENT_QUOTES), "] [", htmlspecialchars($s . "'\"", ENT_NOQUOTES | ENT_SUBSTITUTE), "]\n";
}
echo htmlspecialchars("<a href='x'>\"&amp;&#039;&#x41;&bogus;&</a>"), "\n";
echo htmlspecialchars("<a href='x'>\"&amp;&#039;&#x41;&bogus;&</a>", ENT_QUOTES, 'UTF-8', false), "\n";
echo htmlspecialchars("'\"", ENT_COMPAT), " ", htmlspecialchars("'\"", ENT_HTML5 | ENT_QUOTES), " ", htmlspecialchars("'\"", ENT_XML1 | ENT_QUOTES), " ", htmlspecialchars("'\"", ENT_XHTML | ENT_QUOTES), "\n";
echo htmlspecialchars("a\x01b\x7fc", ENT_QUOTES | ENT_DISALLOWED | ENT_HTML5 | ENT_SUBSTITUTE), " ", htmlspecialchars("&apos;&hellip;", ENT_HTML5, null, false), " ", htmlspecialchars("&apos;&hellip;", ENT_HTML401, null, false), "\n";
echo htmlspecialchars("<&>\"'", ENT_QUOTES, "ISO-8859-1"), " ", htmlspecialchars("<&>", ENT_QUOTES, "windows-1252"), " ", htmlspecialchars("<\xc2\xc2\xbf>", ENT_QUOTES | ENT_SUBSTITUTE, "utf-8"), " ", htmlspecialchars("<\xc2\xc2\xbf>", ENT_QUOTES | ENT_SUBSTITUTE, ""), "\n";
echo "[", htmlspecialchars(""), "] [", htmlspecialchars("", ENT_QUOTES, "UTF-8"), "] ", htmlspecialchars(12.5), " ", htmlspecialchars("x", 3.0), "\n";
