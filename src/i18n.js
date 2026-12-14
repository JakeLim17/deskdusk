// 화면 언어. 한국어 원문을 열쇠로 쓰고, 영어일 때만 아래 표에서 바꾼다.
// 저장된 선택이 없으면 시스템 언어가 한국어일 때 한국어, 아니면 영어.
(function () {
  let lang = null;
  try { lang = localStorage.getItem('tw-lang'); } catch (e) {}
  if (lang !== 'ko' && lang !== 'en') lang = (navigator.language || 'en').toLowerCase().startsWith('ko') ? 'ko' : 'en';
  window.LANG = lang;

  const EN = {
    // 머리글·공통
    'DeskDusk': 'DeskDusk', '설정': 'Settings', '닫기': 'Close', '쉬는 중': 'Idle',
    '사용량을 읽는 중이에요': 'Reading usage…', '사용량을 읽지 못했어요. 잠시 뒤 다시 시도해요.': 'Could not read usage. Will retry shortly.',
    '세션 {0}개 작업 중': '{0} active session(s)', '{0} 갱신': 'updated {0}',
    '{0} {1} 한도가 곧 초기화돼요': '{0} {1} limit resets soon', '{0} {1} 한도가 {2} 뒤 초기화돼요': '{0} {1} limit resets in {2}',
    '오늘 {0} 토큰을 태웠어요': '{0} tokens burned today', '오늘 {0}': 'Today {0}',
    // 카드
    '지금 풍경': 'Scene now', '사용 한도': 'Usage limits', '오늘 태운 토큰': 'Tokens today', '토큰 리듬': 'Token rhythm',
    '최근 1시간': 'last hour', '1시간 전': '1h ago', '30분 전': '30m ago', '지금': 'now',
    '오늘 어디서 태웠나': 'Where it went today', '새 입력': 'New input', '캐시': 'Cache', '출력': 'Output',
    'API로 썼다면': 'If billed via API', '추정': 'est.', 'API 환산 {0}': 'API equiv. {0}', 'API 환산 비용': 'API-equivalent cost',
    '구독료가 아니에요. 같은 양을 API로 썼다면 들었을 정가예요.': 'Not your subscription fee. This is the list price if the same usage went through the API.',
    '구독료 아님 · API 정가 기준 · 요금표 {0}': 'not a subscription fee · API list price · rates as of {0}', '최근 7일': 'Last 7 days', '7일 {0}': '7 days {0}', '오늘': 'Today',
    '분당 {0}': '{0}/min', '캐시 비중 {0}': 'cache share {0}', '오늘은 아직 태운 토큰이 없어요.': 'No tokens burned yet today.',
    // 한도
    '미연결': 'Not connected', '준비 중': 'Coming soon', '{0}를 설치하면 여기에 표시돼요.': 'Install {0} to see it here.',
    '{0} 사용량은 아직 읽지 못해요.': '{0} usage is not supported yet.', '초기화됐어요. 다음 사용 때 갱신돼요': 'Reset. Updates the next time you use it',
    '초기화까지 {0}': 'resets in {0}', '초기화 시각 정보가 없어요': 'No reset time available',
    '한도 값이 아직 없어요. 오늘 {0} 토큰': 'No limit data yet. {0} tokens today', '{0} 기준 · 오늘 {1} 토큰': 'as of {0} · {1} tokens today',
    // 예측
    '이 속도라면': 'At this pace', '· 추정값': '· estimate', '계산 중이에요': 'Calculating…', '도달': 'Full', '주의': 'Warning', '여유': 'OK',
    '{0} {1} 한도가 다 찼어요': '{0} {1} limit is full', '초기화까지 {0} · {1}': 'resets in {0} · {1}',
    '{0} {1} 한도가 거의 다 찼어요': '{0} {1} limit is almost full', '{0} 기준 {1} · 초기화까지 {2}': '{1} as of {0} · resets in {2}',
    '{0} {1} 한도가 {2}쯤 도달해요': '{0} {1} limit will be hit around {2}', '초기화({0})보다 {1} 빨라요.': 'That\'s {1} before it resets ({0}).',
    '지금 속도면 한도까지 여유가 있어요': 'At this pace you will stay under the limits', '한도 값이 아직 없어요': 'No limit data yet',
    'CLI를 한 번 쓰면 값이 기록돼요.': 'Use the CLI once to record a value.',
    // 풍경 글자
    '이른 아침': 'Early morning', '한낮': 'Midday', '늦은 오후': 'Late afternoon', '해질녘': 'Dusk', '밤': 'Night',
    '고요': 'Calm', '맑음': 'Clear', '구름': 'Cloudy', '가랑비': 'Drizzle', '비': 'Rain', '눈발': 'Flurries', '함박눈': 'Heavy snow',
    '뿌연 하늘': 'Hazy', '황사': 'Dust', '황사 바람': 'Dust storm', '먹구름': 'Dark clouds', '소나기': 'Showers', '뇌우': 'Thunderstorm',
    '한도 {0} · {1}': 'Limit {0} · {1}', '한도 정보가 없어 실제 시각 기준이에요': 'No limit data, so this follows the real time of day',
    '미리보기 중이에요': 'Previewing',
    // 설정
    '풍경': 'Scene', '도시': 'City', '바다': 'Sea', '벚꽃': 'Cherry Blossom', '호수': 'Lake', '네온': 'Neon', '궁궐': 'Palace', '첨성대': 'Observatory', '개발자': 'Developer', '디자이너': 'Designer', '작가': 'Writer', '카페': 'Café',
    '빨리 태울 때의 날씨': 'Weather when burning fast', '날씨': 'Weather', '계절 따라': 'By season', '눈': 'Snow',
    '표시할 서비스': 'Services to show', '표시할 서비스(여러 개 선택)': 'Services to show (multi-select)', '서비스 선택': 'Services',
    '표시할 카드': 'Cards to show', '시계': 'Clock', '어디서 태웠나': 'Where it went', '그림 배경': 'Painted background',
    '로그인할 때 자동 실행': 'Launch at login', '메뉴바에 표시': 'Menu bar shows', '서비스마다': 'Each service', '가장 많이 찬 한도': 'Fullest limit',
    '알림': 'Notifications', '한도 경고 알림 (80%, 95%)': 'Limit alerts (80%, 95%)', '새 판 알림': 'New version alerts', '새 판이 준비되면 판마다 한 번 알려요. 「자동 업데이트」가 켜져 있을 때만 확인해요.': 'Notifies once per version when an update is ready. Checks only while "Automatic updates" is on.',
    'DeskDusk 새 판 {0} 준비 완료': 'DeskDusk {0} is ready', '다시 시작하거나 종료하면 새 판으로 바뀌어요.': 'Restart or quit the app to switch to the new version.', 'DeskDusk 새 판 {0} 나왔어요': 'DeskDusk {0} is available', '대시보드나 메뉴바 메뉴에서 받을 수 있어요.': 'Get it from the dashboard or the menu bar menu.', '언어': 'Language',
    '풍경 미리보기': 'Scene preview', '값의 출처': 'Data sources', '카드 위치·크기 처음으로': 'Reset card layout', '카드 고정': 'Lock cards',
    '카드는 끌어서 옮기고, 오른쪽 아래 모서리를 끌어 크기를 바꿀 수 있어요.': 'Drag cards to move them; drag the bottom-right corner to resize.',
    '한도가 찰수록 해가 지고, 빨리 태울수록 날씨가 거칠어져요.': 'The fuller your limits, the later the day; the faster you burn, the rougher the weather.',
    '한도 사용률': 'Limit used', '태우는 속도': 'Burn rate', '실제 값으로 돌아가기': 'Back to real values',
    '이 컴퓨터의 기록만 읽어요': 'Reads only local logs',
    '기본 설정에서는 로그인 정보를 읽지 않고 인터넷으로 보내는 것도 없어요. 한도 값은 각 도구를 마지막으로 쓴 시점의 값이라, 그 뒤로 안 썼다면 실제와 다를 수 있어요.':
      'By default no credentials are read and nothing is sent over the network. Limit values are from the last time you used each tool, so they may be stale.',
    'Claude 한도는 터미널에서 Claude Code를 쓸 때 새 값으로 바뀌어요.': 'Claude limits update when you use Claude Code in a terminal.',
    // 값의 출처
    'Antigravity 한도 보기': 'Show Antigravity limits', '선택 기능 · Antigravity 한도 보기': 'Optional · Show Antigravity limits', '선택 기능 · 정확한 Claude 한도 가져오기': 'Optional · Fetch exact Claude limits', '한도 보기 켜는 곳으로 가기': 'Go to the setting that shows limits', '연결 상태 열기': 'Open Connection status', '모델별 한도는 선택 기능이에요. 켜는 곳으로 가기': 'Per-model limits are optional. Go to the setting', '앱에서 직접': 'from the app', '실행 중인 Antigravity · {0}': 'running Antigravity · {0}', 'Antigravity가 꺼져 있어 값 없음': 'no value, Antigravity is not running',
    '설정의 「연결 상태」에서 한도 보기를 켤 수 있어요.': 'You can turn on limits under "Connection" in Settings.',
    'Antigravity를 켜면 한도가 보여요.': 'Limits show while Antigravity is running.', 'Antigravity의 응답 형식이 바뀐 것 같아요. 한도를 읽지 못했어요.': 'Antigravity seems to have changed its response format, so limits could not be read.',
    '주의: Antigravity는 한도를 파일에 남기지 않아요. 이 기능은 이 컴퓨터에서 실행 중인 Antigravity에 직접 물어요. 구글이 공개하거나 문서로 안내한 방법이 아니고, Antigravity 약관에는 이런 사용을 허용한다는 내용도 금지한다는 내용도 없어요. 업데이트로 언제든 안 될 수 있어요. 이 점을 이해하고 본인 책임으로 쓸 때만 켜세요.': 'Caution: Antigravity does not write its limits to files. This feature asks the Antigravity app running on this computer directly. This is not a method Google has published or documented, and the Antigravity terms neither allow nor prohibit this kind of use. It can stop working with any update. Turn it on only if you understand this and accept the risk yourself.',
    '켜면 Antigravity가 켜져 있는 동안 1분마다 남은 한도를 받아 와요. 요청은 이 컴퓨터 밖으로 나가지 않고, 구글 로그인 정보는 읽지 않아요. Antigravity가 실행 중에 적어 두는 로컬 접속 정보만 요청에 쓰고 저장하지 않아요. 기본은 꺼짐이에요.': 'When on, remaining limits are fetched every minute while Antigravity is running. Requests never leave this computer and your Google sign-in is not read. Only the local connection details Antigravity writes while running are used for the request, and they are not stored. Off by default.',
    'Antigravity 토큰': 'Antigravity tokens', 'Antigravity 한도': 'Antigravity limits', '기록에 없어 표시하지 않아요': 'not in the logs, so not shown',
    '{0}는 한도를 기록에 남기지 않아 토큰만 보여 줘요.': '{0} does not write its limits to the logs, so only tokens are shown.',
    '{0}를 쓰면 여기에 표시돼요.': 'Shows up once you use {0}.', 'Antigravity를 쓰면 여기에 표시돼요.': 'Shows up once you use Antigravity.',
    '준비 없이 읽어요. Antigravity가 남긴 대화 기록에서 가져와요. 한도는 기록에 없어 보여 주지 않아요.': 'Works with no setup, using the conversation logs Antigravity writes. Limits are not in the logs, so they are not shown.',
    'Claude 토큰': 'Claude tokens', 'Claude 한도': 'Claude limits', 'Codex 토큰': 'Codex tokens', 'Codex 한도': 'Codex limits',
    '세션 기록 · {0}': 'session logs · {0}', '상태줄 · {0}': 'status line · {0}', '기록 없음': 'no logs', '상태줄 값 없음': 'no status line data',
    '값 없음': 'no data', '지원 준비 중': 'coming soon', '설치 안 됨': 'not installed', '소진 예측': 'Pace estimate',
    '지금까지 평균 속도로 추정': 'from average pace so far', '작업 중 세션': 'Active sessions', '최근 3분 안에 기록된 세션 수': 'logs written in the last 3 min',
    '비용에서 빠진 모델': 'Models without a price', '없음': 'none',
    // 시작하기
    '시작하기': 'Get started', '30초면 끝나요': 'takes 30 seconds', '바탕화면에 위젯을 띄웠어요': 'Your widget is on the desktop',
    '다른 창 위에 작게 떠 있어요. 바탕화면에 깔아 두려면 위젯을 오른쪽 클릭해 「항상 위에 두기」를 끄거나, 메뉴바 메뉴의 「위젯을 다른 창 위에 띄우기」를 끄세요. 모양과 내용도 오른쪽 클릭으로 바꿔요.': 'It floats above other windows. To keep it on the desktop instead, right-click the widget and turn off "Keep on top", or turn off "Float widgets above windows" in the menu bar menu. Right-click to change its shape and contents too.',
    'Claude 한도를 정확하게 볼까요?': 'Want exact Claude limits?',
    '켜면 이 컴퓨터의 Claude Code 로그인 정보로 Anthropic 서버에 한도를 물어요. 켜면 macOS가 「security」라는 이름으로 키체인 접근을 물어요. Mac 암호를 넣고 「항상 허용」을 눌러 주세요. 터미널에서 Claude Code(claude)에 한 번 로그인돼 있어야 해요. 끄면 로컬 기록만 읽어요.': 'When on, DeskDusk asks Anthropic for your limits using the Claude Code login on this computer. macOS will ask for keychain access under the name "security"; enter your Mac password and choose "Always Allow". You need to have signed in to Claude Code (claude) in a terminal once. When off, only local logs are read.',
    '컴퓨터를 켤 때 같이 켤까요?': 'Start with your computer?', '로그인할 때 창 없이 위젯과 메뉴바 요약만 올라와요.': 'At login, only the widget and menu bar summary appear, with no window.',
    '이 창은 닫아도 돼요. 메뉴바의 DeskDusk 아이콘에서 다시 열 수 있고, 모두 「설정」에서 나중에 바꿀 수 있어요.': 'You can close this window. Reopen it from the DeskDusk menu bar icon; everything can be changed later in Settings.',
    '끌어서 옮기기 · 오른쪽 클릭으로 꾸미기': 'Drag to move · Right-click to customize',
    // 연결 상태
    '연결 상태': 'Connections', '로그인하지 않아요': 'no sign-in', 'Codex 토큰과 한도': 'Codex tokens and limits',
    'DeskDusk는 기본 설정에서 Claude나 OpenAI에 접속하지 않아요. Claude Code와 Codex가 쓸 때마다 이 컴퓨터에 남기는 기록 파일을 읽을 뿐이에요.':
      'By default DeskDusk never connects to Claude or OpenAI. It only reads the log files that Claude Code and Codex write on this computer as you use them.',
    '준비 없이 읽어요. Claude Code가 남긴 세션 기록에서 가져와요.': 'Works with no setup, using the session logs Claude Code writes.',
    '준비 없이 읽어요. Codex가 남긴 세션 기록에서 가져와요.': 'Works with no setup, using the session logs Codex writes.',
    'Claude Code를 쓰면 여기에 표시돼요.': 'Shows up once you use Claude Code.', 'Codex를 쓰면 여기에 표시돼요.': 'Shows up once you use Codex.',
    '연결됨. 터미널에서 Claude Code를 쓸 때마다 새 값으로 바뀌어요.': 'Connected. Updates whenever you use Claude Code in a terminal.',
    '연결됨. 터미널에서 Claude Code를 한 번 쓰면 값이 들어와요.': 'Connected. Use Claude Code in a terminal once to get the first value.',
    '다른 상태줄을 쓰고 있어 자동으로 연결하지 않아요. README의 안내대로 직접 연결할 수 있어요.': 'You already use another status line, so this is not set up automatically. See the README to connect by hand.',
    'Claude Code가 설치되어 있지 않아요.': 'Claude Code is not installed.',
    '아직 연결되지 않았어요. Claude Code는 한도 값을 기록에 남기지 않아서 한 번 연결이 필요해요.': 'Not connected yet. Claude Code does not write limits to its logs, so this needs a one-time setup.',
    '연결하려면 Node.js가 필요해요.': 'Node.js is required to connect.',
    '연결 끊기': 'Disconnect', 'Claude 한도 연결하기': 'Connect Claude limits', '앱에서만 동작해요': 'Works in the app only',
    '연결했어요. 터미널에서 Claude Code를 한 번 쓰면 값이 들어와요.': 'Connected. Use Claude Code in a terminal once to get the first value.',
    '연결을 끊었어요.': 'Disconnected.',
    '연결하면 Claude 설정 파일(~/.claude/settings.json)의 상태줄 항목 하나만 바꾸고, 바꾸기 전에 같은 폴더에 백업을 남겨요.':
      'Connecting changes only the status line entry in ~/.claude/settings.json and leaves a backup next to it first.',
    '설정의 「연결 상태」에서 연결할 수 있어요.': 'Connect it under Settings → Connections.',
    // 정확한 Claude 한도 가져오기(선택 기능)
    '정확한 Claude 한도 가져오기': 'Fetch exact Claude limits', '서버에서 직접': 'from server', '서버 직접 조회 · {0}': 'fetched from server · {0}',
    '켜면 이 컴퓨터에 저장된 Claude Code 로그인 정보로 Anthropic 서버에 한도를 10분마다 물어요. 켜면 macOS가 「security」라는 이름으로 키체인 접근을 물어요. Mac 암호를 넣고 「항상 허용」을 눌러 주세요. 터미널에서 Claude Code(claude)에 한 번 로그인돼 있어야 해요. 로그인 정보는 요청에만 쓰고 저장하지 않아요. 터미널 Claude Code에 로그인된 계정의 값이 나와요. 기본은 꺼짐이에요.':
      'When on, DeskDusk asks Anthropic for your limits every 10 minutes using the Claude Code login stored on this computer. macOS will ask for keychain access under the name "security"; enter your Mac password and choose "Always Allow". You need to have signed in to Claude Code (claude) in a terminal once. The login is used only for that request and is never stored. Values are for the account signed in to terminal Claude Code. Off by default.',
    '켰어요. 곧 새 값으로 바뀌어요.': 'On. Values will update shortly.', '껐어요.': 'Off.',
    '로그인이 만료됐어요. Claude Code를 한 번 실행하면 다시 받아 와요.': 'Login expired. Run Claude Code once to refresh it.',
    '로그인이 만료됐거나 권한이 없어요. Claude Code를 한 번 실행해 주세요.': 'Login expired or access was denied. Run Claude Code once.',
    '서버가 잠시 요청을 막았어요. 30분 뒤 다시 물어요.': 'The server is rate limiting requests. Will retry in 30 minutes.',
    '서버에 연결하지 못했어요.': 'Could not reach the server.', '서버 응답 형식이 바뀐 것 같아요.': 'The server response format seems to have changed.',
    'Claude Code 로그인 정보를 찾지 못했어요. 터미널에서 Claude Code에 로그인해 주세요.': 'No Claude Code login found. Sign in to Claude Code in a terminal.',
    'Claude Code 로그인 정보를 읽지 못했어요.': 'Could not read the Claude Code login.',
    // 알림·메뉴
    '{0} {1} 한도가 {2}%를 넘었어요': '{0} {1} limit passed {2}%', '지금 {0} · 초기화까지 {1}': 'now {0} · resets in {1}',
    '대시보드 열기': 'Open dashboard', '종료': 'Quit',
    '모양': 'Shape', '풍경과 숫자': 'Scene and numbers', '숫자 띠': 'Number strip', '풍경만': 'Scene only',
    '보여 줄 항목': 'Show', '풍경 글자': 'Scene name', '한도 막대': 'Limit bars', '초기화까지 남은 시간': 'Time until reset',
    '오늘 토큰과 속도': 'Tokens today and rate', 'API 환산 비용': 'API-equivalent cost', '서비스': 'Services', '대시보드 따라가기': 'Follow dashboard',
    '위젯 하나 더 띄우기': 'Add another widget', '화면 가운데로 옮기기': 'Move to center of screen', '항상 위에 두기': 'Keep on top', '이 위젯 닫기': 'Close this widget',
    '위젯을 오른쪽 클릭하면 모양과 내용을 바꿀 수 있어요.': 'Right-click a widget to change its shape and contents.',
    '바탕화면 위젯': 'Desktop widget', '바탕화면 위젯 켜고 끄기': 'Toggle desktop widget', '위젯을 다른 창 위에 띄우기': 'Float widgets above windows', '가장 많이 찬 것': 'Fullest', '{0}를 쓰면 여기에 표시돼요. 설정 폴더를 옮겨 쓰신다면 기록 폴더를 직접 골라 주세요.': 'Use {0} and it shows up here. If you moved its config folder, choose the log folder yourself.', '기록 폴더 고르기': 'Choose log folder', '기록 폴더': 'Log folders', '고르기': 'Choose', '기본으로': 'Reset', '찾지 못함': 'not found', '기본 위치로 되돌렸어요.': 'Reset to the default location.', '이 폴더에서 기록을 찾지 못했어요. 안에 「projects」 폴더가 있는 설정 폴더를 골라 주세요.': 'No logs found in this folder. Choose the config folder that contains a "projects" folder.', '이 폴더에서 기록을 찾지 못했어요. 안에 「sessions」 폴더가 있는 설정 폴더를 골라 주세요.': 'No logs found in this folder. Choose the config folder that contains a "sessions" folder.', '다시 시작해 {0}로 업데이트': 'Restart to update to {0}', '새 판을 받아 두었어요. 누르면 바꾸고 다시 켜요. 앱을 종료할 때도 바뀌어요.': 'A new version is downloaded. Click to install it and restart; it also installs when you quit.', '자동 업데이트': 'Automatic updates', '하루 한 번 GitHub에서 새 판을 확인해 받아 두고, 다시 시작하거나 종료할 때 바꿔요. 판 번호 말고는 아무것도 보내지 않아요.': 'Checks GitHub once a day, downloads a new version, and installs it when you restart or quit. Only the app version is sent.', '주의: 이 기능은 이 컴퓨터의 Claude Code 로그인 토큰으로 Anthropic 서버에 직접 물어요. Claude Code 공식 문서는 다른 개발자의 앱이 Claude 로그인 정보나 세션 토큰을 다루는 것을 허용하지 않고, Anthropic이 사전 통보 없이 계정에 조치할 수 있다고 적고 있어요. 위험을 이해하고 본인 책임으로 쓸 때만 켜세요.': 'Warning: this feature asks Anthropic\'s server directly using the Claude Code login token on this computer. Claude Code\'s official documentation does not allow third-party apps to handle Claude login credentials or session tokens, and says Anthropic may act on accounts without prior notice. Turn it on only if you understand the risk and accept it yourself.', '위 내용을 이해했어요': 'I understand the above', '켜면 Fable 같은 모델별 한도까지 10분마다 받아 와요. macOS가 「security」라는 이름으로 키체인 접근을 물으면 Mac 암호를 넣고 「항상 허용」을 눌러 주세요. 터미널에서 Claude Code(claude)에 한 번 로그인돼 있어야 해요. 로그인 정보는 요청에만 쓰고 저장하지 않아요. 기본은 꺼짐이에요.': 'When on, DeskDusk fetches limits, including per-model ones such as Fable, every 10 minutes. If macOS asks for keychain access under the name "security", enter your Mac password and choose "Always Allow". You need to have signed in to Claude Code (claude) in a terminal once. The login is used only for that request and never stored. Off by default.', '더 자세한 한도는 선택 기능이에요': 'More detailed limits are optional', 'Fable 같은 모델별 한도나 데스크톱 앱에서 쓴 양까지 보려면 설정 → 연결 상태의 「정확한 Claude 한도 가져오기」를 켤 수 있어요. 약관상 위험이 있어 경고를 읽고 동의해야 켜져요.': 'To see per-model limits such as Fable, or usage from the desktop app, you can turn on "Fetch exact Claude limits" under Settings → Connections. Because of a terms-of-service risk, it only turns on after you read and accept a warning.', '처음 사용 안내': 'Getting started', '풍경으로 보는 사용량': 'Usage as a landscape', '한도가 찰수록 하루가 저물어요': 'The fuller your limits, the later the day', '아침에서 한낮, 노을, 밤으로 바뀌어요. 빨리 쓸수록 날씨가 거칠어져요.': 'It moves from morning to midday, dusk, and night. The faster you burn, the rougher the weather.', '오른쪽 위 「사용 한도」': 'Usage limits, top right', '서비스마다 5시간·주간 한도와 초기화까지 남은 시간이 나와요.': 'Each service shows its 5-hour and weekly limits and the time until they reset.', '나머지 카드': 'The other cards', '오늘 쓴 토큰, 최근 7일, 어느 프로젝트에서 썼는지, API로 썼다면 얼마였을지 보여 줘요. 카드는 끌어서 옮기고 설정에서 숨길 수 있어요.': 'Tokens today, the last 7 days, which projects used them, and what it would cost through the API. Drag cards to move them, or hide them in Settings.', 'Claude 연결': 'Connect Claude', '토큰 사용량은 바로 보여요': 'Token usage shows up right away', 'Claude Code를 쓰면 이 컴퓨터에 남는 기록을 읽어요. 로그인하지 않아요.': 'DeskDusk reads the logs Claude Code leaves on this computer. There\'s no sign-in.', 'Claude Code가 필요해요': 'You need Claude Code', 'Pro 이상 요금제에서 쓸 수 있어요. 터미널에서 아래 명령으로 설치하고, 새 터미널에서 claude를 실행해 로그인해요.': 'It needs a Pro plan or higher. Install it with the command below in a terminal, then run claude in a new terminal and sign in.', '한도(%)는 한 번 연결해요': 'Connect once to see limits (%)', 'Claude Code는 한도 값을 기록에 남기지 않아서, 상태줄로 넘겨주는 값을 받아 적도록 한 번 연결해요. 그 뒤 터미널에서 Claude Code를 쓸 때마다 값이 바뀌어요.': 'Claude Code doesn\'t write limits to its logs, so connect once to record what it passes to its status line. After that, values update whenever you use Claude Code in a terminal.', 'Claude Code를 설치하고 로그인한 뒤 이 단계로 다시 오면 연결할 수 있어요.': 'Install Claude Code and sign in, then come back to this step to connect.', '준비할 것이 없어요': 'Nothing to set up', 'Codex CLI를 쓰면 토큰과 한도가 기록에 남아 그대로 보여 줘요.': 'Codex CLI writes tokens and limits to its logs, and DeskDusk shows them as they are.', '안 쓰는 서비스는 끄세요': 'Turn off services you don\'t use', '설정의 「표시할 서비스」에서 화면에 남길 서비스를 골라요.': 'Choose which services stay on screen under Settings → Services to show.', '위젯과 메뉴바': 'Widgets and the menu bar', '메뉴바에 보일 한도를 고를 수 있어요': 'Choose the limit the menu bar shows', '설정의 「메뉴바에 표시」에서 서비스마다 5시간, 주간 등 보일 한도를 골라요. 위젯의 큰 숫자도 같이 바뀌어요.': 'Under Settings → Menu bar shows, pick the limit (5-hour, weekly, and so on) for each service. The widget\'s big number follows it.', '이전': 'Back', '다음': 'Next', '설정의 「처음 사용 안내」에서 언제든 다시 볼 수 있어요.': 'You can open this again anytime from Settings → Getting started.', '이 컴퓨터에 Claude Code 로그인 정보가 없어요. 터미널에서 claude를 실행해 로그인한 뒤 이 기능을 다시 켜 주세요.': 'No Claude Code login on this computer. Run claude in a terminal, sign in, then turn this on again.', '키체인 접근을 허락하지 않아 한도를 가져오지 못했어요. 이 기능을 껐다 켜면 다시 물어요(「security」 창에서 「항상 허용」).': 'Keychain access was not allowed, so limits could not be fetched. Turn this off and on to be asked again (choose "Always Allow" in the "security" window).', '새 판 {0} 받기': 'Update to {0}', '새 판 알림': 'Check for updates', '하루 한 번 GitHub에 최신 판을 물어봐요. 판 번호 말고는 아무것도 보내지 않아요.': 'Checks GitHub once a day. Only the app version is sent.', '지금 판은 {0}이에요. 누르면 내려받는 페이지가 열려요.': 'You have version {0}. Click to open the download page.', '응용 프로그램 폴더로 옮겨 주세요': 'Move DeskDusk to Applications', '지금은 내려받은 파일 안에서 바로 실행 중이에요. 종료한 뒤 DeskDusk를 응용 프로그램 폴더로 끌어 놓고 거기서 실행해 주세요. 그래야 디스크를 꺼내도 꺼지지 않고 새 판으로 바꾸기도 쉬워요.': 'DeskDusk is running straight from the downloaded file. Quit it, drag DeskDusk into the Applications folder, and open it from there, so it keeps running after you eject the disk and updates stay simple.', '메뉴바와 위젯의 큰 숫자에 보일 한도예요.': 'Choose which limit the menu bar and the widget\'s big number show.', '{0} 한도': '{0} limit',
  };

  // T('원문 {0}', 값…) → 언어에 맞는 글자
  // 윈도우에서는 맥 용어를 바꾼다: 메뉴바 → 트레이, 키체인 안내는 뺀다(윈도우는 로그인 정보 파일을 읽는다).
  // 주소에 ?plat=win 을 붙이면 다른 곳에서도 윈도우 문구를 볼 수 있다(점검용).
  const WIN = /Windows/.test(navigator.userAgent || '') || /[?&]plat=win\b/.test(location.search || '');
  window.IS_WIN = WIN;
  function plat(s) {
    if (!WIN || typeof s !== 'string') return s;
    return s
      .replace(' 켜면 macOS가 「security」라는 이름으로 키체인 접근을 물어요. Mac 암호를 넣고 「항상 허용」을 눌러 주세요. 터미널에서 Claude Code(claude)에 한 번 로그인돼 있어야 해요.', ' Claude Code(claude)에 한 번 로그인돼 있어야 해요.')
      .replace(' macOS will ask for keychain access under the name \"security\"; enter your Mac password and choose \"Always Allow\". You need to have signed in to Claude Code (claude) in a terminal once.', ' You need to have signed in to Claude Code (claude) once.')
      .replace(' macOS가 「security」라는 이름으로 키체인 접근을 물으면 Mac 암호를 넣고 「항상 허용」을 눌러 주세요.', '')
      .replace(' If macOS asks for keychain access under the name "security", enter your Mac password and choose "Always Allow".', '')
      .replace(/메뉴바/g, '트레이')
      .replace(/Menu bar/g, 'Tray')
      .replace(/menu bar/g, 'tray');
  }

  window.T = function (ko) {
    const args = arguments;
    const s = plat(lang === 'en' && Object.prototype.hasOwnProperty.call(EN, ko) ? EN[ko] : ko);
    return s.replace(/\{(\d)\}/g, (m, i) => (args[+i + 1] === undefined ? '' : String(args[+i + 1])));
  };

  // 정적 마크업의 글자와 aria-label을 바꾼다(영어일 때, 그리고 윈도우 용어로 바꿀 때).
  window.translateDom = function (root) {
    if (lang !== 'en' && !WIN) return;
    const en = lang === 'en';
    const walker = document.createTreeWalker(root || document.body, NodeFilter.SHOW_TEXT);
    const nodes = [];
    while (walker.nextNode()) nodes.push(walker.currentNode);
    for (const n of nodes) {
      const raw = n.nodeValue, key = raw.trim();
      if (!key) continue;
      const out = plat(en && Object.prototype.hasOwnProperty.call(EN, key) ? EN[key] : key);
      if (out !== key) n.nodeValue = raw.replace(key, out);
    }
    for (const attr of ['aria-label', 'title']) {
      (root || document).querySelectorAll('[' + attr + ']').forEach((el) => {
        const k = el.getAttribute(attr);
        const out = plat(en && Object.prototype.hasOwnProperty.call(EN, k) ? EN[k] : k);
        if (out !== k) el.setAttribute(attr, out);
      });
    }
    if (!en) return;
    document.documentElement.lang = 'en';
    if (Object.prototype.hasOwnProperty.call(EN, document.title)) document.title = EN[document.title];
  };
})();
