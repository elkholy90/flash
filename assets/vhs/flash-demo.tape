# Reproducible Charm VHS terminal recording script for Flash releases
# Run: vhs assets/vhs/flash-demo.tape

Output assets/vhs/flash-demo.gif

Set Shell "bash"
Set FontSize 18
Set Width 1280
Set Height 720
Set Theme "TokyoNight"
Set Padding 24
Set TypingSpeed 40ms

Type "flash card --repo . --since 7d"
Enter
Sleep 2.5s

Type "flash redteam"
Enter
Sleep 2.5s

Type "flash streak --repo . --badge"
Enter
Sleep 2s

Type "flash lease set --deny-cmd retrieval_bench --max-repeat-fail 2"
Enter
Sleep 2s

Type "flash steer 'Wire Stage 12 before benchmarking' --halt"
Enter
Sleep 2.5s
