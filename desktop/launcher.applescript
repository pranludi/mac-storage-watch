on run
 set cli to quoted form of ((POSIX path of (path to me)) & "Contents/Resources/storage-cli")
 set menuItems to {"빠른 스캔", "홈 아래 폴더 지정", "제외 경로 지정 후 빠른 스캔", "홈 전체 심층 스캔", "최근 보고서 열기"}
 if (system attribute "MSW_MANUAL_ACTION") is "quick" then
  set picked to {"빠른 스캔"}
 else
  set picked to choose from list menuItems with title "Mac Storage Watch" with prompt "로컬 읽기 전용 · 스캔이 끝나면 보고서를 엽니다." default items {"빠른 스캔"} OK button name "실행" cancel button name "취소"
 end if
 if picked is false then return
 set action to " watch quick"
 if item 1 of picked is "최근 보고서 열기" then
  set action to " report"
 else if item 1 of picked is "홈 전체 심층 스캔" then
  display dialog "홈 전체의 메타데이터를 확인합니다. 시간이 오래 걸리거나 접근 권한을 요청할 수 있습니다. 중단이 필요하면 터미널에서 scan home을 사용하세요." buttons {"취소", "스캔 시작"} default button "취소" cancel button "취소"
  set action to " watch home"
 else if item 1 of picked is "제외 경로 지정 후 빠른 스캔" then
  set exclusions to text returned of (display dialog "제외할 홈 상대 경로를 한 줄에 하나씩 입력하세요." default answer ".npm" with title "Mac Storage Watch")
  repeat with x in paragraphs of exclusions
   if (contents of x) is not "" then set action to action & " " & quoted form of (contents of x)
  end repeat
 else if item 1 of picked is "홈 아래 폴더 지정" then
  set folderPath to text returned of (display dialog "홈 기준 상대 경로를 입력하세요." default answer ".cargo/registry" with title "Mac Storage Watch")
  if folderPath is "home" or folderPath is "quick" or folderPath is "" then
   display alert "폴더 경로를 입력하세요. home과 quick은 예약어입니다."
   return
  end if
  set action to " watch " & quoted form of folderPath
 end if
 try
  do shell script cli & action
 on error msg
  display alert "Mac Storage Watch" message msg
 end try
end run
