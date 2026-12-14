use crate::config::LanguagePref;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Locale {
    Ko,
    En,
}

impl Locale {
    pub const fn code(self) -> &'static str {
        match self {
            Locale::Ko => "ko",
            Locale::En => "en",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "ko" => Some(Locale::Ko),
            "en" => Some(Locale::En),
            _ => None,
        }
    }
}

impl LanguagePref {
    pub const fn resolve(self, system_locale: Locale) -> Locale {
        match self {
            LanguagePref::System => system_locale,
            LanguagePref::Ko => Locale::Ko,
            LanguagePref::En => Locale::En,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextKey {
    AppName,
    DefaultSkinName,
    // Context & Tray Menus
    HideCharacter,
    ShowCharacter,
    AddCharacter,
    SkinRefresh,
    SkinOpenEditor,
    SkinOpenFolder,
    SkinExportTemplate,
    SizeMenu,
    SizeTiny,
    SizeSmallish,
    SizeSmall,
    SizeNormal,
    SizeLarge,
    SizeHuge,
    RestTimingMenu,
    AlwaysOnTop,
    LockPosition,
    BringHere,
    BringHereJump,
    CloseThisCharacter,
    CloseAction,
    ShowAll,
    HideAll,
    ArrangeAll,
    AutoStart,
    LanguageMenu,
    LangSystem,
    LangKorean,
    LangEnglish,
    AboutAndGuide,
    QuitAll,
    Quit,
    // Dialogs & Notifications
    AlreadyRunningTip,
    AboutTitle,
    AboutBody,
    ExportSuccessTitle,
    OpenFolderErrorTitle,
    ExportErrorTitle,
    // Skin Editor Labels (plain user-friendly wording)
    EditorWindowTitle,
    EditorNewSkin,
    EditorLoadSkin,
    EditorSkinName,
    EditorSaveAndApply,
    EditorApplyToCurrent,
    EditorAddAsCharacter,
    EditorSavedStatus,
    EditorProcessingStatus,
    EditorActionSlots,
    EditorAddImagesOrGif,
    EditorMoodRest,
    EditorMoodTyping,
    EditorMoodFast,
    EditorMoodBack,
    EditorMoodEnter,
    EditorSlotTray,
    EditorBgSection,
    EditorBgMode,
    EditorBgModeOuter,
    EditorBgModeAll,
    EditorBgModeAi,
    EditorColorRange,
    EditorSoftenEdges,
    EditorCleanEdgeHalo,
    EditorCleanTinySpecks,
    EditorPickColor,
    EditorAutoCornerColor,
    EditorBrushTool,
    EditorToolNone,
    EditorToolErase,
    EditorToolRestore,
    EditorBrushSize,
    EditorCompareBeforeAfter,
    EditorApplyCurrentFrame,
    EditorApplyAllFrames,
    EditorSpriteSection,
    EditorSplitByGrid,
    EditorGridRows,
    EditorGridCols,
    EditorGridMargin,
    EditorGridSpacing,
    EditorAutoSplit,
    EditorAutoSplitMinArea,
    EditorAutoTrimAlign,
    EditorMaxOutputSize,
    EditorMaxOutputKeep,
    EditorPreviewSection,
    EditorPreviewTypeHere,
    EditorDisplaySettings,
    EditorOverallScale,
    EditorAutoFitSize,
    EditorCrispPixelArt,
    EditorEnterHoldTime,
    EditorPerActionSize,
    EditorPlaybackSpeed,
    EditorFrameList,
    EditorMoveLeft,
    EditorMoveRight,
    EditorDuplicate,
    EditorFlipHorizontal,
    EditorDeleteFrame,
    EditorCopyFrom,
    EditorNoFramesHint,
    // Skin Editor Hover Tooltips
    TipNewSkin,
    TipLoadSkin,
    TipSkinName,
    TipLanguageToggle,
    TipSaveAndApply,
    TipApplyToCurrent,
    TipAddAsCharacter,
    TipAddImagesOrGif,
    TipMoodRest,
    TipMoodTyping,
    TipMoodFast,
    TipMoodBack,
    TipMoodEnter,
    TipSlotTray,
    TipBgModeOuter,
    TipBgModeAll,
    TipBgModeAi,
    TipColorRange,
    TipSoftenEdges,
    TipCleanEdgeHalo,
    TipCleanTinySpecks,
    TipPickColor,
    TipAutoCornerColor,
    TipBrushErase,
    TipBrushRestore,
    TipCompareBeforeAfter,
    TipApplyCurrentFrame,
    TipApplyAllFrames,
    TipSplitByGrid,
    TipAutoSplit,
    TipAutoTrimAlign,
    TipMaxOutputSize,
    TipOverallScale,
    TipAutoFitSize,
    TipCrispPixelArt,
    TipEnterHoldTime,
    TipPerActionSize,
    TipPlaybackSpeed,
    TipPreviewTypeHere,
}

pub fn tr(locale: Locale, key: TextKey) -> &'static str {
    use TextKey::*;
    match (locale, key) {
        (Locale::Ko, AppName) | (Locale::En, AppName) => "Desk Mate",
        (Locale::Ko, DefaultSkinName) => "기본 (내장)",
        (Locale::En, DefaultSkinName) => "Default (Built-in)",

        (Locale::Ko, HideCharacter) => "캐릭터 숨기기",
        (Locale::En, HideCharacter) => "Hide Character",
        (Locale::Ko, ShowCharacter) => "보이기",
        (Locale::En, ShowCharacter) => "Show",
        (Locale::Ko, AddCharacter) => "새 캐릭터 추가",
        (Locale::En, AddCharacter) => "Add Character",
        (Locale::Ko, SkinRefresh) => "현재 스킨 새로고침",
        (Locale::En, SkinRefresh) => "Reload Current Skin",
        (Locale::Ko, SkinOpenEditor) => "스킨 에디터 열기",
        (Locale::En, SkinOpenEditor) => "Open Skin Editor",
        (Locale::Ko, SkinOpenFolder) => "스킨 폴더 열기",
        (Locale::En, SkinOpenFolder) => "Open Skins Folder",
        (Locale::Ko, SkinExportTemplate) => "기본 이미지 내보내기 (템플릿)",
        (Locale::En, SkinExportTemplate) => "Export Default Template",
        (Locale::Ko, SizeMenu) => "크기",
        (Locale::En, SizeMenu) => "Size",
        (Locale::Ko, SizeTiny) => "아주 작게",
        (Locale::En, SizeTiny) => "Tiny",
        (Locale::Ko, SizeSmallish) => "조금 작게",
        (Locale::En, SizeSmallish) => "Extra Small",
        (Locale::Ko, SizeSmall) => "작게",
        (Locale::En, SizeSmall) => "Small",
        (Locale::Ko, SizeNormal) => "보통",
        (Locale::En, SizeNormal) => "Medium",
        (Locale::Ko, SizeLarge) => "크게",
        (Locale::En, SizeLarge) => "Large",
        (Locale::Ko, SizeHuge) => "아주 크게",
        (Locale::En, SizeHuge) => "Huge",
        (Locale::Ko, RestTimingMenu) => "쉬는 타이밍",
        (Locale::En, RestTimingMenu) => "Idle Delay",
        (Locale::Ko, AlwaysOnTop) => "항상 맨 위에 보이기",
        (Locale::En, AlwaysOnTop) => "Always on Top",
        (Locale::Ko, LockPosition) => "위치 고정 (끌어서 못 옮기게)",
        (Locale::En, LockPosition) => "Lock Position",
        (Locale::Ko, BringHere) => "제자리로 데려오기",
        (Locale::En, BringHere) => "Reset Position",
        (Locale::Ko, BringHereJump) => "여기 있어요! (점프)",
        (Locale::En, BringHereJump) => "Jump Here!",
        (Locale::Ko, CloseThisCharacter) => "이 캐릭터 닫기",
        (Locale::En, CloseThisCharacter) => "Close This Character",
        (Locale::Ko, CloseAction) => "닫기",
        (Locale::En, CloseAction) => "Close",
        (Locale::Ko, ShowAll) => "모두 보이기",
        (Locale::En, ShowAll) => "Show All",
        (Locale::Ko, HideAll) => "모두 숨기기",
        (Locale::En, HideAll) => "Hide All",
        (Locale::Ko, ArrangeAll) => "모두 제자리로 모으기",
        (Locale::En, ArrangeAll) => "Arrange All",
        (Locale::Ko, AutoStart) => "Windows 시작할 때 자동으로 켜기",
        (Locale::En, AutoStart) => "Launch at Windows Startup",
        (Locale::Ko, LanguageMenu) => "언어 / Language",
        (Locale::En, LanguageMenu) => "Language / 언어",
        (Locale::Ko, LangSystem) => "시스템 기본값 (System)",
        (Locale::En, LangSystem) => "System Default",
        (Locale::Ko, LangKorean) => "한국어",
        (Locale::En, LangKorean) => "한국어 (Korean)",
        (Locale::Ko, LangEnglish) => "English",
        (Locale::En, LangEnglish) => "English",
        (Locale::Ko, AboutAndGuide) => "정보 / 스킨 가이드",
        (Locale::En, AboutAndGuide) => "About / Skin Guide",
        (Locale::Ko, QuitAll) => "모두 종료",
        (Locale::En, QuitAll) => "Quit All",
        (Locale::Ko, Quit) => "종료",
        (Locale::En, Quit) => "Quit",

        (Locale::Ko, AlreadyRunningTip) => {
            "이미 켜져 있어요! 메뉴는 캐릭터를 오른쪽 클릭하거나, 오른쪽 아래 ^ 안의 아이콘을 눌러 주세요."
        }
        (Locale::En, AlreadyRunningTip) => {
            "Desk Mate is already running! Right-click a character or the tray icon to open the menu."
        }
        (Locale::Ko, AboutTitle) => "Desk Mate 안내",
        (Locale::En, AboutTitle) => "About Desk Mate",
        (Locale::Ko, AboutBody) => {
            "타이핑에 맞춰 바탕화면의 캐릭터가 함께 반응하는 앱이에요.\n키보드는 눌렸다는 신호만 사용하며, 입력 내용은 저장하거나 전송하지 않아요.\n\n[여러 캐릭터 띄우기]\n• 우클릭 → '새 캐릭터 추가'로 최대 12마리까지 띄울 수 있어요.\n• 각 캐릭터의 스킨, 크기, 위치, 항상 맨 위, 위치 고정을 따로 설정할 수 있어요.\n\n[나만의 스킨 만들기]\n• 메뉴에서 '스킨 에디터 열기'를 누르면 이미지나 GIF를 등록하고 배경을 지워 바로 스킨을 만들 수 있어요."
        }
        (Locale::En, AboutBody) => {
            "A lightweight desktop companion that reacts to your typing.\nOnly key-press events are used; typed text is never recorded or sent over any network.\n\n[Multiple Characters]\n• Right-click → 'Add Character' to run up to 12 characters at once.\n• Each character keeps its own skin, size, position, topmost, and lock settings.\n\n[Custom Skins]\n• Open 'Skin Editor' from the menu to import images or GIFs, remove backgrounds, and apply your skin live."
        }
        (Locale::Ko, ExportSuccessTitle) => "템플릿 내보내기 완료",
        (Locale::En, ExportSuccessTitle) => "Template Exported",
        (Locale::Ko, OpenFolderErrorTitle) => "스킨 폴더 열기 실패",
        (Locale::En, OpenFolderErrorTitle) => "Could Not Open Folder",
        (Locale::Ko, ExportErrorTitle) => "템플릿 내보내기 오류",
        (Locale::En, ExportErrorTitle) => "Export Error",

        // Skin Editor labels
        (Locale::Ko, EditorWindowTitle) => "Desk Mate 스킨 에디터",
        (Locale::En, EditorWindowTitle) => "Desk Mate Skin Editor",
        (Locale::Ko, EditorNewSkin) => "새 스킨",
        (Locale::En, EditorNewSkin) => "New Skin",
        (Locale::Ko, EditorLoadSkin) => "불러오기",
        (Locale::En, EditorLoadSkin) => "Load Skin",
        (Locale::Ko, EditorSkinName) => "스킨 이름",
        (Locale::En, EditorSkinName) => "Skin Name",
        (Locale::Ko, EditorSaveAndApply) => "저장 및 적용",
        (Locale::En, EditorSaveAndApply) => "Save & Apply",
        (Locale::Ko, EditorApplyToCurrent) => "현재 캐릭터에 적용",
        (Locale::En, EditorApplyToCurrent) => "Apply to Character",
        (Locale::Ko, EditorAddAsCharacter) => "새 캐릭터로 추가",
        (Locale::En, EditorAddAsCharacter) => "Add as New Character",
        (Locale::Ko, EditorSavedStatus) => "저장 완료! 바탕화면 캐릭터에 반영되었습니다.",
        (Locale::En, EditorSavedStatus) => "Saved! Changes applied to desktop characters.",
        (Locale::Ko, EditorProcessingStatus) => "이미지 처리 중...",
        (Locale::En, EditorProcessingStatus) => "Processing image...",
        (Locale::Ko, EditorActionSlots) => "동작 슬롯",
        (Locale::En, EditorActionSlots) => "Actions",
        (Locale::Ko, EditorAddImagesOrGif) => "이미지 / GIF 추가",
        (Locale::En, EditorAddImagesOrGif) => "Add Images / GIF",
        (Locale::Ko, EditorMoodRest) => "휴식",
        (Locale::En, EditorMoodRest) => "Idle",
        (Locale::Ko, EditorMoodTyping) => "일반 타이핑",
        (Locale::En, EditorMoodTyping) => "Typing",
        (Locale::Ko, EditorMoodFast) => "빠른 타이핑",
        (Locale::En, EditorMoodFast) => "Fast Typing",
        (Locale::Ko, EditorMoodBack) => "백스페이스",
        (Locale::En, EditorMoodBack) => "Backspace",
        (Locale::Ko, EditorMoodEnter) => "엔터",
        (Locale::En, EditorMoodEnter) => "Enter",
        (Locale::Ko, EditorSlotTray) => "트레이 아이콘",
        (Locale::En, EditorSlotTray) => "Tray Icon",

        (Locale::Ko, EditorBgSection) => "배경 지우기",
        (Locale::En, EditorBgSection) => "Remove Background",
        (Locale::Ko, EditorBgMode) => "지우기 방식",
        (Locale::En, EditorBgMode) => "Method",
        (Locale::Ko, EditorBgModeOuter) => "바깥 배경만 지우기",
        (Locale::En, EditorBgModeOuter) => "Remove Outer Background",
        (Locale::Ko, EditorBgModeAll) => "같은 색 모두 지우기",
        (Locale::En, EditorBgModeAll) => "Remove All Matching Color",
        (Locale::Ko, EditorBgModeAi) => "AI 자동 배경 제거",
        (Locale::En, EditorBgModeAi) => "AI Auto Remove",
        (Locale::Ko, EditorColorRange) => "색상 범위",
        (Locale::En, EditorColorRange) => "Color Range",
        (Locale::Ko, EditorSoftenEdges) => "테두리 부드럽게",
        (Locale::En, EditorSoftenEdges) => "Soften Edges",
        (Locale::Ko, EditorCleanEdgeHalo) => "테두리 배경색 제거",
        (Locale::En, EditorCleanEdgeHalo) => "Clean Edge Halo",
        (Locale::Ko, EditorCleanTinySpecks) => "작은 점 정리",
        (Locale::En, EditorCleanTinySpecks) => "Clean Tiny Specks",
        (Locale::Ko, EditorPickColor) => "배경색 찍기",
        (Locale::En, EditorPickColor) => "Pick Background Color",
        (Locale::Ko, EditorAutoCornerColor) => "모서리 자동 선택",
        (Locale::En, EditorAutoCornerColor) => "Auto-Pick Corner Color",
        (Locale::Ko, EditorBrushTool) => "수동 보정 도구",
        (Locale::En, EditorBrushTool) => "Touch-up Tool",
        (Locale::Ko, EditorToolNone) => "선택 안 함",
        (Locale::En, EditorToolNone) => "None",
        (Locale::Ko, EditorToolErase) => "지우개",
        (Locale::En, EditorToolErase) => "Eraser",
        (Locale::Ko, EditorToolRestore) => "복원 브러시",
        (Locale::En, EditorToolRestore) => "Restore Brush",
        (Locale::Ko, EditorBrushSize) => "브러시 크기",
        (Locale::En, EditorBrushSize) => "Brush Size",
        (Locale::Ko, EditorCompareBeforeAfter) => "원본 비교",
        (Locale::En, EditorCompareBeforeAfter) => "Show Original",
        (Locale::Ko, EditorApplyCurrentFrame) => "이 프레임만 적용",
        (Locale::En, EditorApplyCurrentFrame) => "Apply to This Frame",
        (Locale::Ko, EditorApplyAllFrames) => "모든 프레임에 적용",
        (Locale::En, EditorApplyAllFrames) => "Apply to All Frames",

        (Locale::Ko, EditorSpriteSection) => "스프라이트 만들기",
        (Locale::En, EditorSpriteSection) => "Make Sprites",
        (Locale::Ko, EditorSplitByGrid) => "칸으로 나누기",
        (Locale::En, EditorSplitByGrid) => "Split by Grid",
        (Locale::Ko, EditorGridRows) => "세로 칸",
        (Locale::En, EditorGridRows) => "Rows",
        (Locale::Ko, EditorGridCols) => "가로 칸",
        (Locale::En, EditorGridCols) => "Columns",
        (Locale::Ko, EditorGridMargin) => "바깥 여백",
        (Locale::En, EditorGridMargin) => "Margin",
        (Locale::Ko, EditorGridSpacing) => "칸 간격",
        (Locale::En, EditorGridSpacing) => "Spacing",
        (Locale::Ko, EditorAutoSplit) => "캐릭터 자동 분리",
        (Locale::En, EditorAutoSplit) => "Auto-Split Frames",
        (Locale::Ko, EditorAutoSplitMinArea) => "최소 크기(px)",
        (Locale::En, EditorAutoSplitMinArea) => "Min Area (px)",
        (Locale::Ko, EditorAutoTrimAlign) => "빈 여백 자동 자르기",
        (Locale::En, EditorAutoTrimAlign) => "Auto-Trim & Align",
        (Locale::Ko, EditorMaxOutputSize) => "최대 크기",
        (Locale::En, EditorMaxOutputSize) => "Max Size",
        (Locale::Ko, EditorMaxOutputKeep) => "원본 유지",
        (Locale::En, EditorMaxOutputKeep) => "Original",

        (Locale::Ko, EditorPreviewSection) => "실시간 미리보기",
        (Locale::En, EditorPreviewSection) => "Live Preview",
        (Locale::Ko, EditorPreviewTypeHere) => "여기에 타자를 쳐서 움직임을 확인해 보세요",
        (Locale::En, EditorPreviewTypeHere) => "Type here to test character reactions",
        (Locale::Ko, EditorDisplaySettings) => "캐릭터 표시 설정",
        (Locale::En, EditorDisplaySettings) => "Display Settings",
        (Locale::Ko, EditorOverallScale) => "전체 배율",
        (Locale::En, EditorOverallScale) => "Overall Scale",
        (Locale::Ko, EditorAutoFitSize) => "크기 자동 맞추기",
        (Locale::En, EditorAutoFitSize) => "Auto-Fit Size",
        (Locale::Ko, EditorCrispPixelArt) => "도트 선명하게",
        (Locale::En, EditorCrispPixelArt) => "Crisp Pixel Art",
        (Locale::Ko, EditorEnterHoldTime) => "엔터 자세 유지 시간",
        (Locale::En, EditorEnterHoldTime) => "Enter Pose Hold Time",
        (Locale::Ko, EditorPerActionSize) => "동작별 크기 조절",
        (Locale::En, EditorPerActionSize) => "Per-Action Size",
        (Locale::Ko, EditorPlaybackSpeed) => "재생 속도 (초당 프레임)",
        (Locale::En, EditorPlaybackSpeed) => "Playback Speed (FPS)",

        (Locale::Ko, EditorFrameList) => "프레임 목록",
        (Locale::En, EditorFrameList) => "Frames",
        (Locale::Ko, EditorMoveLeft) => "앞으로",
        (Locale::En, EditorMoveLeft) => "Left",
        (Locale::Ko, EditorMoveRight) => "뒤로",
        (Locale::En, EditorMoveRight) => "Right",
        (Locale::Ko, EditorDuplicate) => "복제",
        (Locale::En, EditorDuplicate) => "Duplicate",
        (Locale::Ko, EditorFlipHorizontal) => "좌우 뒤집기",
        (Locale::En, EditorFlipHorizontal) => "Flip H",
        (Locale::Ko, EditorDeleteFrame) => "삭제",
        (Locale::En, EditorDeleteFrame) => "Delete",
        (Locale::Ko, EditorCopyFrom) => "복사해 오기",
        (Locale::En, EditorCopyFrom) => "Copy from",
        (Locale::Ko, EditorNoFramesHint) => "이미지나 GIF 파일을 이 창으로 끌어다 놓거나 '이미지 / GIF 추가' 버튼을 눌러 주세요.",
        (Locale::En, EditorNoFramesHint) => "Drag and drop images or a GIF into this window, or click 'Add Images / GIF'.",

        // Tooltips (plain, friendly 1-2 sentences)
        (Locale::Ko, TipNewSkin) => "빈 스킨 작업을 새로 시작합니다.",
        (Locale::En, TipNewSkin) => "Start a fresh blank skin project.",
        (Locale::Ko, TipLoadSkin) => "skins 폴더에 저장된 스킨이나 기본 스킨을 불러와 수정합니다.",
        (Locale::En, TipLoadSkin) => "Load an existing skin or the built-in default to edit.",
        (Locale::Ko, TipSkinName) => "우클릭 메뉴와 트레이 목록에 표시될 이름입니다.",
        (Locale::En, TipSkinName) => "The name shown in the character and tray menus.",
        (Locale::Ko, TipLanguageToggle) => "편집 중인 작업을 유지한 채 화면 언어를 한국어와 영어로 바로 바꿉니다.",
        (Locale::En, TipLanguageToggle) => "Switch the interface between Korean and English immediately without losing work.",
        (Locale::Ko, TipSaveAndApply) => "모든 프레임을 투명 PNG로 저장하고 바탕화면 캐릭터에 즉시 반영합니다.",
        (Locale::En, TipSaveAndApply) => "Save all frames as transparent PNGs and refresh running characters immediately.",
        (Locale::Ko, TipApplyToCurrent) => "방금 저장한 스킨을 현재 바탕화면 캐릭터에 바로 입힙니다.",
        (Locale::En, TipApplyToCurrent) => "Switch your active desktop character to this saved skin.",
        (Locale::Ko, TipAddAsCharacter) => "이 스킨으로 새 캐릭터를 바탕화면에 한 마리 더 띄웁니다.",
        (Locale::En, TipAddAsCharacter) => "Spawn an additional desktop character using this skin.",
        (Locale::Ko, TipAddImagesOrGif) => "PNG, JPG, WebP, BMP 이미지 또는 움직이는 GIF 파일을 현재 동작에 추가합니다.",
        (Locale::En, TipAddImagesOrGif) => "Add PNG, JPG, WebP, BMP images or an animated GIF to the selected action.",
        (Locale::Ko, TipMoodRest) => "키보드를 치지 않고 쉴 때 보여줄 동작입니다.",
        (Locale::En, TipMoodRest) => "Shown when you stop typing and the character rests.",
        (Locale::Ko, TipMoodTyping) => "보통 속도로 키보드를 칠 때 재생되는 기본 동작입니다.",
        (Locale::En, TipMoodTyping) => "Default animation played while typing at normal speed.",
        (Locale::Ko, TipMoodFast) => "빠르게 타자를 칠 때 전환되는 동작입니다. 비워 두면 일반 타이핑을 사용합니다.",
        (Locale::En, TipMoodFast) => "Played while typing quickly. Falls back to Typing if empty.",
        (Locale::Ko, TipMoodBack) => "백스페이스 키로 글자를 지울 때 보여줄 동작입니다.",
        (Locale::En, TipMoodBack) => "Played when pressing Backspace to delete text.",
        (Locale::Ko, TipMoodEnter) => "엔터 키를 눌렀을 때 강조해서 보여줄 동작입니다.",
        (Locale::En, TipMoodEnter) => "Emphasized animation played when pressing Enter.",
        (Locale::Ko, TipSlotTray) => "작업표시줄 오른쪽 알림 영역에 표시할 작은 아이콘입니다. 비워 두면 자동 생성합니다.",
        (Locale::En, TipSlotTray) => "Small icon shown in the system tray. Auto-generated if left empty.",
        (Locale::Ko, TipBgModeOuter) => "이미지 테두리부터 이어진 배경만 투명하게 지웁니다. 캐릭터 안쪽의 비슷한 색은 유지됩니다.",
        (Locale::En, TipBgModeOuter) => "Removes only background pixels connected to the outer border, keeping similar colors inside the character.",
        (Locale::Ko, TipBgModeAll) => "화면 전체에서 고른 색과 비슷한 부분을 모두 지웁니다. 팔 사이처럼 닫힌 빈 공간도 함께 지워집니다.",
        (Locale::En, TipBgModeAll) => "Removes every matching color across the entire image, including closed gaps inside arms or loops.",
        (Locale::Ko, TipBgModeAi) => "복잡한 배경에서도 캐릭터만 자동으로 찾아 배경을 지웁니다. 로컬 AI 모델(models/*.onnx)이 있을 때 활성화됩니다.",
        (Locale::En, TipBgModeAi) => "Automatically separates the character from complex backgrounds. Enabled when a local ONNX model exists in models/.",
        (Locale::Ko, TipColorRange) => "값을 높이면 고른 색과 조금 다른 색까지 더 넓게 지웁니다. 배경이 남으면 조금씩 올려 보세요.",
        (Locale::En, TipColorRange) => "Higher values remove a wider range of similar colors. Increase slightly if background patches remain.",
        (Locale::Ko, TipSoftenEdges) => "캐릭터 윤곽선을 부드럽게 다듬어 거친 계단 현상을 줄입니다.",
        (Locale::En, TipSoftenEdges) => "Smooths alpha edges around the character to reduce jagged outlines.",
        (Locale::Ko, TipCleanEdgeHalo) => "캐릭터 가장자리에 살짝 남은 원래 배경 색상을 없애 깔끔하게 정리합니다.",
        (Locale::En, TipCleanEdgeHalo) => "Removes faint original background color tint left along semi-transparent edges.",
        (Locale::Ko, TipCleanTinySpecks) => "배경을 지운 뒤 주변에 남은 작은 먼지나 점 조각을 자동으로 없앱니다.",
        (Locale::En, TipCleanTinySpecks) => "Automatically erases tiny isolated pixel specks left behind after removing the background.",
        (Locale::Ko, TipPickColor) => "이미지 위의 배경 부분을 클릭해 지울 색상을 직접 고릅니다.",
        (Locale::En, TipPickColor) => "Click a background pixel on the canvas to choose the color to remove.",
        (Locale::Ko, TipAutoCornerColor) => "이미지 네 모서리의 색을 분석해 가장 많은 색을 배경색으로 자동 선택합니다.",
        (Locale::En, TipAutoCornerColor) => "Automatically selects the most common color from the four corners of the image.",
        (Locale::Ko, TipBrushErase) => "이미지 위를 드래그해 남은 배경 부분을 직접 지웁니다.",
        (Locale::En, TipBrushErase) => "Drag over the canvas to manually erase leftover background areas.",
        (Locale::Ko, TipBrushRestore) => "지워진 부분을 드래그해 원본 그림으로 되돌립니다.",
        (Locale::En, TipBrushRestore) => "Drag over erased areas to restore pixels from the original image.",
        (Locale::Ko, TipCompareBeforeAfter) => "켜면 배경을 지우기 전의 원본 이미지를 보여 주어 결과를 쉽게 비교할 수 있습니다.",
        (Locale::En, TipCompareBeforeAfter) => "Toggle to inspect the original image before background removal.",
        (Locale::Ko, TipApplyCurrentFrame) => "현재 보고 있는 프레임 한 장에만 배경 지우기 설정을 적용합니다.",
        (Locale::En, TipApplyCurrentFrame) => "Run background removal only on the currently selected frame.",
        (Locale::Ko, TipApplyAllFrames) => "현재 동작의 모든 프레임에 같은 배경 지우기 설정을 한 번에 적용합니다.",
        (Locale::En, TipApplyAllFrames) => "Run the same background removal settings across every frame in this action.",
        (Locale::Ko, TipSplitByGrid) => "여러 동작이 일정하게 나열된 이미지를 가로·세로 칸 수에 맞춰 프레임으로 나눕니다.",
        (Locale::En, TipSplitByGrid) => "Slice a sprite sheet arranged in uniform rows and columns into individual frames.",
        (Locale::Ko, TipAutoSplit) => "투명 배경으로 떨어진 각 캐릭터 그림을 자동으로 찾아 개별 프레임으로 나눕니다.",
        (Locale::En, TipAutoSplit) => "Automatically detect and extract separate characters surrounded by transparency.",
        (Locale::Ko, TipAutoTrimAlign) => "캐릭터 주변의 투명한 여백을 자르고 모든 프레임의 발 위치를 맞춰 흔들림을 막습니다.",
        (Locale::En, TipAutoTrimAlign) => "Trim empty borders and align every frame at bottom-center to stop jittering.",
        (Locale::Ko, TipMaxOutputSize) => "원본 그림이 너무 클 때 긴 변을 기준으로 알맞게 줄여 가볍게 저장합니다.",
        (Locale::En, TipMaxOutputSize) => "Downscale oversized images by their longest side to keep skins lightweight.",
        (Locale::Ko, TipOverallScale) => "스킨 전체의 기본 표시 크기를 키우거나 줄입니다.",
        (Locale::En, TipOverallScale) => "Adjust the overall size multiplier for the entire skin.",
        (Locale::Ko, TipAutoFitSize) => "원본 그림 크기와 상관없이 캐릭터 창 크기에 알맞게 자동으로 조절합니다.",
        (Locale::En, TipAutoFitSize) => "Automatically fit sprites into the character window regardless of source resolution.",
        (Locale::Ko, TipCrispPixelArt) => "도트·픽셀아트 그림이 흐려지지 않고 또렷하게 확대되도록 표시합니다.",
        (Locale::En, TipCrispPixelArt) => "Use sharp nearest-neighbor scaling so pixel art stays crisp when enlarged.",
        (Locale::Ko, TipEnterHoldTime) => "엔터 키를 누른 뒤 휴식 동작으로 돌아가기 전까지 자세를 유지하는 시간(초)입니다.",
        (Locale::En, TipEnterHoldTime) => "Minimum seconds to hold the Enter pose before returning to Idle.",
        (Locale::Ko, TipPerActionSize) => "휴식·타이핑·엔터 등 동작마다 크기가 다를 때 비율을 개별적으로 맞춥니다.",
        (Locale::En, TipPerActionSize) => "Fine-tune the relative size multiplier for the currently selected action.",
        (Locale::Ko, TipPlaybackSpeed) => "애니메이션의 초당 프레임 수입니다. 0으로 두면 타이핑 속도에 맞춰 자동으로 빨라집니다.",
        (Locale::En, TipPlaybackSpeed) => "Frames per second for this action. Set to 0 to scale dynamically with typing speed.",
        (Locale::Ko, TipPreviewTypeHere) => "이 입력창에 아무 글자나 입력해 타이핑·백스페이스·엔터 반응을 바로 확인합니다.",
        (Locale::En, TipPreviewTypeHere) => "Type anything here to preview Typing, Fast, Backspace, and Enter animations.",
    }
}

pub fn fmt_skin_menu(locale: Locale, skin_name: &str) -> String {
    match locale {
        Locale::Ko => format!("스킨 ({skin_name})"),
        Locale::En => format!("Skin ({skin_name})"),
    }
}

pub fn fmt_running_characters(locale: Locale, count: usize) -> String {
    match locale {
        Locale::Ko => format!("띄워진 캐릭터 ({count}마리)"),
        Locale::En => format!("Active Characters ({count})"),
    }
}

pub fn fmt_character_label(locale: Locale, index: usize, name: &str) -> String {
    match locale {
        Locale::Ko => format!("{index}. {name}"),
        Locale::En => format!("{index}. {name}"),
    }
}

pub fn fmt_character_label_hidden(locale: Locale, index: usize, name: &str) -> String {
    match locale {
        Locale::Ko => format!("{index}. {name} (숨김)"),
        Locale::En => format!("{index}. {name} (Hidden)"),
    }
}

pub fn fmt_tray_tooltip(locale: Locale, count: usize, first_name: &str) -> String {
    let raw = if count <= 1 {
        format!("Desk Mate - {first_name}")
    } else {
        match locale {
            Locale::Ko => format!("Desk Mate ({count}마리)"),
            Locale::En => format!("Desk Mate ({count})"),
        }
    };
    raw.chars().take(63).collect()
}

pub fn fmt_rest_option(locale: Locale, rest_ms: u32) -> String {
    match (locale, rest_ms) {
        (Locale::Ko, 500) => "멈추면 바로 (0.5초) 뒤에 쉬기".to_string(),
        (Locale::Ko, 800) => "멈추면 0.8초 뒤에 쉬기".to_string(),
        (Locale::Ko, 1500) => "멈추면 1.5초 뒤에 쉬기".to_string(),
        (Locale::Ko, 3000) => "멈추면 3초 뒤에 쉬기".to_string(),
        (Locale::Ko, ms) => format!("멈추면 {:.1}초 뒤에 쉬기", ms as f32 / 1000.0),
        (Locale::En, 500) => "Rest after 0.5s (Quick)".to_string(),
        (Locale::En, ms) => format!("Rest after {:.1}s", ms as f32 / 1000.0),
    }
}

pub fn fmt_max_instances(locale: Locale, max: usize) -> String {
    match locale {
        Locale::Ko => format!("최대 {max}마리까지 띄울 수 있어요."),
        Locale::En => format!("You can run up to {max} characters at once."),
    }
}

pub fn fmt_export_success(locale: Locale, path: &str) -> String {
    match locale {
        Locale::Ko => format!(
            "기본 이미지 템플릿을 내보냈어요!\n\n경로:\n{path}\n\n이 폴더를 복사해서 새 폴더를 만들고 이미지를 교체하면 스킨 메뉴에 자동으로 나타납니다."
        ),
        Locale::En => format!(
            "Default template exported!\n\nLocation:\n{path}\n\nDuplicate this folder and replace the images to create your own skin."
        ),
    }
}

pub fn fmt_open_folder_error(locale: Locale, msg: &str) -> String {
    match locale {
        Locale::Ko => format!("스킨 폴더를 열 수 없어요:\n{msg}"),
        Locale::En => format!("Could not open the skins folder:\n{msg}"),
    }
}

pub fn fmt_export_error(locale: Locale, msg: &str) -> String {
    match locale {
        Locale::Ko => format!("템플릿 내보내기 중 오류가 발생했어요:\n{msg}"),
        Locale::En => format!("Failed to export template:\n{msg}"),
    }
}
