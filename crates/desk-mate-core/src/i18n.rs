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
    SkinImportZip,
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
    ImportZipSuccessTitle,
    ImportZipErrorTitle,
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
    // Undo / Redo / Clear / Reset / Tabs / Gap-Closing / Magic Wand
    EditorUndo,
    EditorRedo,
    EditorClearAction,
    EditorClearAll,
    EditorResetFrame,
    EditorCloseGap,
    EditorApplyEntireSkin,
    EditorToolMagicWand,
    EditorTabBg,
    EditorTabTouchup,
    EditorTabSprite,
    EditorTrimEntireSkin,
    EditorBgColorLabel,
    EditorCanvasHintPick,
    EditorCanvasHintErase,
    EditorCanvasHintRestore,
    EditorCanvasHintWand,
    EditorStep1Title,
    EditorStep3Title,
    EditorBgAdvanced,
    EditorClearedStatus,
    EditorUndoneStatus,
    EditorRedoneStatus,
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
    TipUndo,
    TipRedo,
    TipClearAction,
    TipClearAll,
    TipResetFrame,
    TipCloseGap,
    TipApplyEntireSkin,
    TipToolMagicWand,
    TipTrimEntireSkin,
    // Welcome screen, required/optional badges, zoom, auto-normalize
    EditorWelcomeTitle,
    EditorWelcomeSubtitle,
    EditorWelcomeNewTitle,
    EditorWelcomeNewDesc,
    EditorWelcomeZipTitle,
    EditorWelcomeZipDesc,
    EditorWelcomeExistingTitle,
    EditorWelcomeExistingDesc,
    EditorBadgeRequired,
    EditorBadgeOptional,
    EditorRequiredHint,
    EditorZoomReset,
    TipZoomPan,
    EditorAutoNormalizeOnSave,
    TipAutoNormalizeOnSave,
    EditorSizeGuideLabel,
    // Skin Gallery, .dmskin, folder/image drop & conflict UX
    SkinOpenGallery,
    SkinImportFolder,
    DropUnsupportedTitle,
    DropUnsupportedBody,
    ImportConflictTitle,
    EditorTabGallery,
    EditorTabEditor,
    GalleryTitle,
    GallerySubtitle,
    GalleryDropHint,
    GalleryImportFileBtn,
    GalleryImportFolderBtn,
    GalleryCreateNewBtn,
    GalleryApplyBtn,
    GalleryAddCharBtn,
    GalleryEditBtn,
    GalleryExportBtn,
    GalleryDeleteBtn,
    GalleryConfirmDeleteBtn,
    GalleryBuiltInBadge,
    GallerySampleBadge,
    GalleryInstallAndApplyBtn,
    GalleryInstalledSection,
    GallerySamplesSection,
    EditorExportPackage,
    TipExportPackage,
    CheckForUpdates,
    FirstRunWelcomeTitle,
    FirstRunWelcomeBody,
    FooterCheckUpdates,
    AboutBtnOpenGitHub,
    AboutBtnCopyEmail,
    AboutBtnCopied,
    AboutBtnCheckUpdates,
    AboutBtnClose,
    FooterCopyEmail,
    FooterEmailCopiedStatus,
}

pub fn tr(locale: Locale, key: TextKey) -> &'static str {
    use TextKey::*;
    match (locale, key) {
        (Locale::Ko, AppName) | (Locale::En, AppName) => "Desk Mate",
        (Locale::Ko, DefaultSkinName) => "기본 (내장)",
        (Locale::En, DefaultSkinName) => "Default (Built-in)",

        (Locale::Ko, HideCharacter) => "잠시 숨기기",
        (Locale::En, HideCharacter) => "Hide Temporarily",
        (Locale::Ko, ShowCharacter) => "다시 보이기",
        (Locale::En, ShowCharacter) => "Show Again",
        (Locale::Ko, AddCharacter) => "새 캐릭터 추가",
        (Locale::En, AddCharacter) => "Add Character",
        (Locale::Ko, SkinRefresh) => "현재 스킨 새로고침",
        (Locale::En, SkinRefresh) => "Reload Current Skin",
        (Locale::Ko, SkinOpenGallery) => "스킨 보관함 열기 (미리보기)...",
        (Locale::En, SkinOpenGallery) => "Open Skin Gallery...",
        (Locale::Ko, SkinOpenEditor) => "스킨 에디터 열기",
        (Locale::En, SkinOpenEditor) => "Open Skin Editor",
        (Locale::Ko, SkinImportZip) => "새 스킨 불러오기 (.dmskin / .zip)...",
        (Locale::En, SkinImportZip) => "Import Skin (.dmskin / .zip)...",
        (Locale::Ko, SkinImportFolder) => "폴더에서 스킨 불러오기...",
        (Locale::En, SkinImportFolder) => "Import Skin from Folder...",
        (Locale::Ko, SkinOpenFolder) => "스킨 폴더 열기",
        (Locale::En, SkinOpenFolder) => "Open Skins Folder",
        (Locale::Ko, SkinExportTemplate) => "기본 스킨 파일로 내보내기",
        (Locale::En, SkinExportTemplate) => "Export Default Skin Files",
        (Locale::Ko, SizeMenu) => "크기",
        (Locale::En, SizeMenu) => "Size",
        (Locale::Ko, SizeTiny) => "아주 작게 (40%)",
        (Locale::En, SizeTiny) => "Tiny (40%)",
        (Locale::Ko, SizeSmallish) => "작게 (65%)",
        (Locale::En, SizeSmallish) => "Small (65%)",
        (Locale::Ko, SizeSmall) => "작게 (65%)",
        (Locale::En, SizeSmall) => "Small (65%)",
        (Locale::Ko, SizeNormal) => "보통 (100%)",
        (Locale::En, SizeNormal) => "Normal (100%)",
        (Locale::Ko, SizeLarge) => "크게 (135%)",
        (Locale::En, SizeLarge) => "Large (135%)",
        (Locale::Ko, SizeHuge) => "아주 크게 (180%)",
        (Locale::En, SizeHuge) => "Huge (180%)",
        (Locale::Ko, RestTimingMenu) => "휴식 전환 시간",
        (Locale::En, RestTimingMenu) => "Idle Delay",
        (Locale::Ko, AlwaysOnTop) => "항상 맨 위에 보이기",
        (Locale::En, AlwaysOnTop) => "Always on Top",
        (Locale::Ko, LockPosition) => "위치 잠금",
        (Locale::En, LockPosition) => "Lock Position",
        (Locale::Ko, BringHere) => "기본 위치로 이동",
        (Locale::En, BringHere) => "Move to Default Spot",
        (Locale::Ko, BringHereJump) => "위치 찾기 (점프)",
        (Locale::En, BringHereJump) => "Find (Jump)",
        (Locale::Ko, CloseThisCharacter) => "이 캐릭터 제거",
        (Locale::En, CloseThisCharacter) => "Remove Character",
        (Locale::Ko, CloseAction) => "제거",
        (Locale::En, CloseAction) => "Remove",
        (Locale::Ko, ShowAll) => "모두 보이기",
        (Locale::En, ShowAll) => "Show All",
        (Locale::Ko, HideAll) => "모두 숨기기",
        (Locale::En, HideAll) => "Hide All",
        (Locale::Ko, ArrangeAll) => "모든 캐릭터 정리 배치",
        (Locale::En, ArrangeAll) => "Arrange All Characters",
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
            "타이핑에 맞춰 바탕화면의 캐릭터가 함께 반응하는 앱이에요.\n키보드는 눌렸다는 신호만 사용하며, 입력 내용은 저장하거나 전송하지 않아요.\n\n[새 스킨 쉽게 적용하기]\n• .dmskin 파일은 더블클릭 한 번으로 설치·적용됩니다.\n• .dmskin, .zip, 압축을 푼 폴더, PNG/GIF/JPG/WebP 이미지를 캐릭터 위로 끌어다 놓으면 바로 적용돼요.\n• 우클릭 → '스킨 보관함 열기'에서 썸네일로 스킨을 고르거나 샘플 스킨을 체험할 수 있어요.\n\n[여러 캐릭터 띄우기]\n• 우클릭 → '새 캐릭터 추가'로 최대 12마리까지 띄울 수 있어요.\n• 각 캐릭터의 스킨, 크기, 위치, 항상 맨 위, 위치 고정을 따로 설정할 수 있어요."
        }
        (Locale::En, AboutBody) => {
            "A lightweight desktop companion that reacts to your typing.\nOnly key-press events are used; typed text is never recorded or sent over any network.\n\n[Easy Skin Setup]\n• Double-click any .dmskin file to install and apply it immediately.\n• Drag and drop a .dmskin, .zip, unzipped folder, or PNG/GIF/JPG/WebP image onto a character.\n• Right-click → 'Open Skin Gallery' to browse thumbnails or try bundled sample skins.\n\n[Multiple Characters]\n• Right-click → 'Add Character' to run up to 12 characters at once.\n• Each character keeps its own skin, size, position, topmost, and lock settings."
        }
        (Locale::Ko, ExportSuccessTitle) => "템플릿 내보내기 완료",
        (Locale::En, ExportSuccessTitle) => "Template Exported",
        (Locale::Ko, OpenFolderErrorTitle) => "스킨 폴더 열기 실패",
        (Locale::En, OpenFolderErrorTitle) => "Could Not Open Folder",
        (Locale::Ko, ExportErrorTitle) => "템플릿 내보내기 오류",
        (Locale::En, ExportErrorTitle) => "Export Error",
        (Locale::Ko, ImportZipSuccessTitle) => "스킨 가져오기 완료",
        (Locale::En, ImportZipSuccessTitle) => "Skin Imported",
        (Locale::Ko, ImportZipErrorTitle) => "스킨 가져오기 실패",
        (Locale::En, ImportZipErrorTitle) => "Import Failed",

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
        (Locale::Ko, EditorActionSlots) => "1. 캐릭터 동작 선택",
        (Locale::En, EditorActionSlots) => "1. Pick Action",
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
        (Locale::Ko, EditorColorRange) => "배경 지우기 강도",
        (Locale::En, EditorColorRange) => "Removal Strength",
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
        (Locale::Ko, EditorSplitByGrid) => "격자 이미지 자르기",
        (Locale::En, EditorSplitByGrid) => "Slice by Grid",
        (Locale::Ko, EditorGridRows) => "세로 칸",
        (Locale::En, EditorGridRows) => "Rows",
        (Locale::Ko, EditorGridCols) => "가로 칸",
        (Locale::En, EditorGridCols) => "Columns",
        (Locale::Ko, EditorGridMargin) => "바깥 여백",
        (Locale::En, EditorGridMargin) => "Margin",
        (Locale::Ko, EditorGridSpacing) => "칸 간격",
        (Locale::En, EditorGridSpacing) => "Spacing",
        (Locale::Ko, EditorAutoSplit) => "캐릭터별 자동 자르기",
        (Locale::En, EditorAutoSplit) => "Auto-Cut Characters",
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
        (Locale::Ko, EditorOverallScale) => "캐릭터 크기 보정",
        (Locale::En, EditorOverallScale) => "Character Size Fine-Tune",
        (Locale::Ko, EditorAutoFitSize) => "다른 캐릭터와 크기 맞추기 (자동)",
        (Locale::En, EditorAutoFitSize) => "Match Standard Character Size (Auto)",
        (Locale::Ko, EditorCrispPixelArt) => "도트 선명하게",
        (Locale::En, EditorCrispPixelArt) => "Crisp Pixel Art",
        (Locale::Ko, EditorEnterHoldTime) => "엔터 후 포즈 유지 (초)",
        (Locale::En, EditorEnterHoldTime) => "Enter Pose Hold (sec)",
        (Locale::Ko, EditorPerActionSize) => "동작별 크기 조절",
        (Locale::En, EditorPerActionSize) => "Per-Action Size",
        (Locale::Ko, EditorPlaybackSpeed) => "움직임 속도",
        (Locale::En, EditorPlaybackSpeed) => "Animation Speed (FPS)",

        (Locale::Ko, EditorFrameList) => "장면(컷) 목록",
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

        (Locale::Ko, EditorUndo) => "되돌리기",
        (Locale::En, EditorUndo) => "Undo",
        (Locale::Ko, EditorRedo) => "다시 실행",
        (Locale::En, EditorRedo) => "Redo",
        (Locale::Ko, EditorClearAction) => "이 동작 비우기",
        (Locale::En, EditorClearAction) => "Clear Action",
        (Locale::Ko, EditorClearAll) => "모두 비우기",
        (Locale::En, EditorClearAll) => "Clear All",
        (Locale::Ko, EditorResetFrame) => "원본 복구",
        (Locale::En, EditorResetFrame) => "Reset Frame",
        (Locale::Ko, EditorCloseGap) => "외곽선 빈틈 보호",
        (Locale::En, EditorCloseGap) => "Protect Outline Gaps",
        (Locale::Ko, EditorApplyEntireSkin) => "모든 동작에 일괄 적용",
        (Locale::En, EditorApplyEntireSkin) => "Apply to Entire Skin",
        (Locale::Ko, EditorToolMagicWand) => "클릭 구역 지우기",
        (Locale::En, EditorToolMagicWand) => "Magic Wand Erase",
        (Locale::Ko, EditorTabBg) => "1. 배경 지우기",
        (Locale::En, EditorTabBg) => "1. Remove Background",
        (Locale::Ko, EditorTabTouchup) => "2. 손으로 다듬기",
        (Locale::En, EditorTabTouchup) => "2. Touch-Up",
        (Locale::Ko, EditorTabSprite) => "3. 자르기 & 정렬",
        (Locale::En, EditorTabSprite) => "3. Slice & Align",
        (Locale::Ko, EditorTrimEntireSkin) => "전체 스킨 여백 자르기",
        (Locale::En, EditorTrimEntireSkin) => "Trim Entire Skin",
        (Locale::Ko, EditorBgColorLabel) => "선택된 배경색",
        (Locale::En, EditorBgColorLabel) => "Background Color",
        (Locale::Ko, EditorCanvasHintPick) => "배경색 찍기 모드: 이미지 위의 배경 부분을 클릭하세요.",
        (Locale::En, EditorCanvasHintPick) => "Color Picker: click any background pixel on the canvas.",
        (Locale::Ko, EditorCanvasHintErase) => "지우개 모드: 지울 부분을 드래그하세요.",
        (Locale::En, EditorCanvasHintErase) => "Eraser: drag across pixels to erase.",
        (Locale::Ko, EditorCanvasHintRestore) => "복원 브러시 모드: 원본으로 되돌릴 부분을 드래그하세요.",
        (Locale::En, EditorCanvasHintRestore) => "Restore Brush: drag across erased areas to bring back original pixels.",
        (Locale::Ko, EditorCanvasHintWand) => "클릭 구역 지우기 모드: 지우고 싶은 배경 구역을 클릭하세요.",
        (Locale::En, EditorCanvasHintWand) => "Magic Wand: click any remaining background pocket to erase it.",
        (Locale::Ko, EditorStep1Title) => "1. 캐릭터 동작 선택",
        (Locale::En, EditorStep1Title) => "1. Pick Action",
        (Locale::Ko, EditorStep3Title) => "3. 미리보기 & 저장 설정",
        (Locale::En, EditorStep3Title) => "3. Preview & Settings",
        (Locale::Ko, EditorBgAdvanced) => "세부 보정 옵션",
        (Locale::En, EditorBgAdvanced) => "Fine-Tuning Options",
        (Locale::Ko, EditorClearedStatus) => "비우기 완료 (Ctrl+Z로 되돌릴 수 있습니다)",
        (Locale::En, EditorClearedStatus) => "Cleared (press Ctrl+Z to undo)",
        (Locale::Ko, EditorUndoneStatus) => "작업을 되돌렸습니다.",
        (Locale::En, EditorUndoneStatus) => "Undone.",
        (Locale::Ko, EditorRedoneStatus) => "작업을 다시 실행했습니다.",
        (Locale::En, EditorRedoneStatus) => "Redone.",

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
        (Locale::Ko, TipUndo) => "방금 한 작업을 이전 상태로 되돌립니다. (단축키: Ctrl+Z)",
        (Locale::En, TipUndo) => "Undo the last edit. (Shortcut: Ctrl+Z)",
        (Locale::Ko, TipRedo) => "되돌린 작업을 다시 적용합니다. (단축키: Ctrl+Y)",
        (Locale::En, TipRedo) => "Redo the undone edit. (Shortcut: Ctrl+Y)",
        (Locale::Ko, TipClearAction) => "현재 선택한 동작의 프레임을 모두 비웁니다. 되돌리기(Ctrl+Z)로 복구할 수 있습니다.",
        (Locale::En, TipClearAction) => "Remove all frames from the selected action. Can be undone with Ctrl+Z.",
        (Locale::Ko, TipClearAll) => "모든 동작과 트레이 아이콘을 한 번에 비워 처음부터 새로 채웁니다.",
        (Locale::En, TipClearAll) => "Clear all actions and the tray icon to start with a blank slate.",
        (Locale::Ko, TipResetFrame) => "현재 프레임의 배경 지우기와 브러시 작업을 취소하고 원본 이미지로 되돌립니다.",
        (Locale::En, TipResetFrame) => "Restore the current frame back to its unmodified original image.",
        (Locale::Ko, TipCloseGap) => "외곽선이 살짝 끊긴 흰색 캐릭터의 속이 같이 지워지지 않도록 틈새를 자동으로 막아 줍니다. 캐릭터 안쪽이 지워지면 값을 올려 보세요.",
        (Locale::En, TipCloseGap) => "Seals small gaps in character outlines so white/light bodies do not get erased. Increase if the character interior disappears.",
        (Locale::Ko, TipApplyEntireSkin) => "휴식·타이핑·엔터 등 등록된 모든 동작의 프레임에 같은 배경 지우기 설정을 한 번에 적용합니다.",
        (Locale::En, TipApplyEntireSkin) => "Apply the current background removal settings across every frame of every action.",
        (Locale::Ko, TipToolMagicWand) => "이미지 안쪽에 남은 배경 구역을 클릭하면 해당 구역만 깔끔하게 지웁니다.",
        (Locale::En, TipToolMagicWand) => "Click an enclosed background pocket on the canvas to erase just that region.",
        (Locale::Ko, TipTrimEntireSkin) => "등록된 모든 동작의 빈 여백을 자르고 발 위치를 한 번에 맞춥니다.",
        (Locale::En, TipTrimEntireSkin) => "Auto-trim margins and bottom-align every action in the skin.",

        (Locale::Ko, EditorWelcomeTitle) => "Desk Mate 스킨 에디터",
        (Locale::En, EditorWelcomeTitle) => "Desk Mate Skin Editor",
        (Locale::Ko, EditorWelcomeSubtitle) => "어떤 작업으로 시작할까요?",
        (Locale::En, EditorWelcomeSubtitle) => "How would you like to get started?",
        (Locale::Ko, EditorWelcomeNewTitle) => "새 스킨 만들기",
        (Locale::En, EditorWelcomeNewTitle) => "Create New Skin",
        (Locale::Ko, EditorWelcomeNewDesc) => "이미지나 GIF를 넣어 처음부터 나만의 캐릭터를 만듭니다.",
        (Locale::En, EditorWelcomeNewDesc) => "Start from scratch with your own images or animated GIFs.",
        (Locale::Ko, EditorWelcomeZipTitle) => "ZIP 스킨 불러와 수정",
        (Locale::En, EditorWelcomeZipTitle) => "Import ZIP Skin to Edit",
        (Locale::Ko, EditorWelcomeZipDesc) => "공유받은 .zip 스킨 파일을 가져와 배경·크기·속도를 다듬습니다.",
        (Locale::En, EditorWelcomeZipDesc) => "Open a shared .zip skin package to tweak images, size, or speed.",
        (Locale::Ko, EditorWelcomeExistingTitle) => "기존 스킨 이어서 편집",
        (Locale::En, EditorWelcomeExistingTitle) => "Edit Existing Skin",
        (Locale::Ko, EditorWelcomeExistingDesc) => "설치된 스킨이나 기본 스킨을 열어 바로 수정합니다.",
        (Locale::En, EditorWelcomeExistingDesc) => "Open an installed skin or the built-in default to edit right away.",
        (Locale::Ko, EditorBadgeRequired) => "필수",
        (Locale::En, EditorBadgeRequired) => "Required",
        (Locale::Ko, EditorBadgeOptional) => "선택",
        (Locale::En, EditorBadgeOptional) => "Optional",
        (Locale::Ko, EditorRequiredHint) => "비워 둔 선택 동작은 '일반 타이핑' 이미지로 자동 채워집니다.",
        (Locale::En, EditorRequiredHint) => "Empty optional actions automatically fall back to Typing.",
        (Locale::Ko, EditorZoomReset) => "맞춤",
        (Locale::En, EditorZoomReset) => "Fit",
        (Locale::Ko, TipZoomPan) => "마우스 휠로 확대·축소하고, 우클릭·휠 클릭 드래그(또는 Space+드래그)로 화면을 이동합니다.",
        (Locale::En, TipZoomPan) => "Scroll to zoom. Right-drag, middle-drag, or hold Space and drag to pan.",
        (Locale::Ko, EditorAutoNormalizeOnSave) => "저장 시 여백·크기 자동 정리",
        (Locale::En, EditorAutoNormalizeOnSave) => "Auto-trim & match size on save",
        (Locale::Ko, TipAutoNormalizeOnSave) => "저장할 때 모든 동작의 투명 여백을 자르고 발 위치를 맞춰 다른 캐릭터와 크기를 통일합니다.",
        (Locale::En, TipAutoNormalizeOnSave) => "Automatically trims dead margins and bottom-aligns frames when saving for uniform sizing.",
        (Locale::Ko, EditorSizeGuideLabel) => "점선: 표준 크기 기준",
        (Locale::En, EditorSizeGuideLabel) => "Dashed box: standard size",

        // Skin Gallery, .dmskin, folder/image drop & conflict UX
        (Locale::Ko, DropUnsupportedTitle) => "지원하지 않는 파일이에요",
        (Locale::En, DropUnsupportedTitle) => "Unsupported File",
        (Locale::Ko, DropUnsupportedBody) => {
            "캐릭터 위에는 아래 파일을 끌어다 놓을 수 있어요:\n• 스킨 패키지 (.dmskin, .zip)\n• 압축을 푼 스킨 폴더\n• 이미지 / 애니메이션 (PNG, GIF, JPG, WebP, BMP)"
        }
        (Locale::En, DropUnsupportedBody) => {
            "You can drop any of the following onto a character:\n• Skin package (.dmskin, .zip)\n• Unzipped skin folder\n• Images / animations (PNG, GIF, JPG, WebP, BMP)"
        }
        (Locale::Ko, ImportConflictTitle) => "같은 이름의 스킨이 이미 있어요",
        (Locale::En, ImportConflictTitle) => "Skin Already Exists",
        (Locale::Ko, EditorTabGallery) => "스킨 보관함",
        (Locale::En, EditorTabGallery) => "Skin Gallery",
        (Locale::Ko, EditorTabEditor) => "스킨 편집",
        (Locale::En, EditorTabEditor) => "Skin Editor",
        (Locale::Ko, GalleryTitle) => "스킨 보관함",
        (Locale::En, GalleryTitle) => "Skin Gallery",
        (Locale::Ko, GallerySubtitle) => "썸네일을 보고 클릭 한 번으로 적용하거나, 파일·폴더·이미지를 끌어다 놓으세요.",
        (Locale::En, GallerySubtitle) => "Browse thumbnails to apply skins in one click, or drop packages, folders, or images here.",
        (Locale::Ko, GalleryDropHint) => "여기로 .dmskin, .zip, 스킨 폴더 또는 PNG/GIF 이미지를 끌어다 놓으면 바로 설치·적용됩니다.",
        (Locale::En, GalleryDropHint) => "Drop a .dmskin, .zip, skin folder, or PNG/GIF image here to install and apply.",
        (Locale::Ko, GalleryImportFileBtn) => ".dmskin / .zip 가져오기",
        (Locale::En, GalleryImportFileBtn) => "Import .dmskin / .zip",
        (Locale::Ko, GalleryImportFolderBtn) => "폴더 가져오기",
        (Locale::En, GalleryImportFolderBtn) => "Import Folder",
        (Locale::Ko, GalleryCreateNewBtn) => "새 스킨 만들기",
        (Locale::En, GalleryCreateNewBtn) => "Create New Skin",
        (Locale::Ko, GalleryApplyBtn) => "적용",
        (Locale::En, GalleryApplyBtn) => "Apply",
        (Locale::Ko, GalleryAddCharBtn) => "추가",
        (Locale::En, GalleryAddCharBtn) => "Add",
        (Locale::Ko, GalleryEditBtn) => "편집",
        (Locale::En, GalleryEditBtn) => "Edit",
        (Locale::Ko, GalleryExportBtn) => "공유",
        (Locale::En, GalleryExportBtn) => "Export",
        (Locale::Ko, GalleryDeleteBtn) => "삭제",
        (Locale::En, GalleryDeleteBtn) => "Delete",
        (Locale::Ko, GalleryConfirmDeleteBtn) => "정말 삭제?",
        (Locale::En, GalleryConfirmDeleteBtn) => "Confirm?",
        (Locale::Ko, GalleryBuiltInBadge) => "내장",
        (Locale::En, GalleryBuiltInBadge) => "Built-in",
        (Locale::Ko, GallerySampleBadge) => "샘플",
        (Locale::En, GallerySampleBadge) => "Sample",
        (Locale::Ko, GalleryInstallAndApplyBtn) => "설치 및 적용",
        (Locale::En, GalleryInstallAndApplyBtn) => "Install & Apply",
        (Locale::Ko, GalleryInstalledSection) => "내 스킨",
        (Locale::En, GalleryInstalledSection) => "My Skins",
        (Locale::Ko, GallerySamplesSection) => "체험용 샘플 스킨",
        (Locale::En, GallerySamplesSection) => "Sample Skins",
        (Locale::Ko, EditorExportPackage) => "공유 파일 저장 (.dmskin)",
        (Locale::En, EditorExportPackage) => "Export .dmskin",
        (Locale::Ko, TipExportPackage) => "다른 사람에게 쉽게 공유할 수 있는 .dmskin 패키지로 내보냅니다. 받은 사람은 더블클릭만으로 설치할 수 있습니다.",
        (Locale::En, TipExportPackage) => "Export as a shareable .dmskin package that others can install with a single double-click.",
        (Locale::Ko, CheckForUpdates) => "업데이트 확인 (GitHub)...",
        (Locale::En, CheckForUpdates) => "Check for Updates (GitHub)...",
        (Locale::Ko, FirstRunWelcomeTitle) => "Desk Mate 설치 및 실행 완료!",
        (Locale::En, FirstRunWelcomeTitle) => "Desk Mate is ready!",
        (Locale::Ko, FirstRunWelcomeBody) => "캐릭터를 드래그해 옮기거나 우클릭해 '스킨 보관함'을 열어보세요. 숨겨진 트레이 아이콘(^)에서도 설정할 수 있어요.",
        (Locale::En, FirstRunWelcomeBody) => "Drag the character anywhere or right-click to open the Skin Gallery. You can also access settings from the system tray (^).",
        (Locale::Ko, FooterCheckUpdates) => "업데이트 확인",
        (Locale::En, FooterCheckUpdates) => "Check for Updates",
        (Locale::Ko, AboutBtnOpenGitHub) => "GitHub 열기",
        (Locale::En, AboutBtnOpenGitHub) => "Open GitHub",
        (Locale::Ko, AboutBtnCopyEmail) => "이메일 복사",
        (Locale::En, AboutBtnCopyEmail) => "Copy Email",
        (Locale::Ko, AboutBtnCopied) => "복사됨! ✓",
        (Locale::En, AboutBtnCopied) => "Copied! ✓",
        (Locale::Ko, AboutBtnCheckUpdates) => "업데이트 확인",
        (Locale::En, AboutBtnCheckUpdates) => "Check Updates",
        (Locale::Ko, AboutBtnClose) => "닫기",
        (Locale::En, AboutBtnClose) => "Close",
        (Locale::Ko, FooterCopyEmail) => "복사",
        (Locale::En, FooterCopyEmail) => "Copy",
        (Locale::Ko, FooterEmailCopiedStatus) => "이메일 주소를 클립보드에 복사했어요: seobaeksol@gmail.com",
        (Locale::En, FooterEmailCopiedStatus) => "Copied email to clipboard: seobaeksol@gmail.com",
    }
}

pub fn fmt_about_body(locale: Locale) -> String {
    let version = crate::APP_VERSION;
    let dev = crate::APP_DEVELOPER;
    let github = crate::APP_GITHUB_URL;
    let email = crate::APP_EMAIL;
    let body = tr(locale, TextKey::AboutBody);
    match locale {
        Locale::Ko => format!(
            "Desk Mate v{version}\n개발자: {dev}\nGitHub: {github}\n문의: {email}\n\n{body}"
        ),
        Locale::En => format!(
            "Desk Mate v{version}\nDeveloper: {dev}\nGitHub: {github}\nContact: {email}\n\n{body}"
        ),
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
        (Locale::Ko, 500) => "0.5초 (빠르게)".to_string(),
        (Locale::Ko, 800) => "0.8초 (기본)".to_string(),
        (Locale::Ko, 1500) => "1.5초".to_string(),
        (Locale::Ko, 3000) => "3초".to_string(),
        (Locale::Ko, ms) => format!("{:.1}초", ms as f32 / 1000.0),
        (Locale::En, 500) => "0.5s (Quick)".to_string(),
        (Locale::En, 800) => "0.8s (Default)".to_string(),
        (Locale::En, 1500) => "1.5s".to_string(),
        (Locale::En, 3000) => "3s".to_string(),
        (Locale::En, ms) => format!("{:.1}s", ms as f32 / 1000.0),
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

pub fn fmt_import_zip_success(locale: Locale, display_name: &str) -> String {
    match locale {
        Locale::Ko => format!("'{display_name}' 스킨을 가져와 바로 적용했어요!"),
        Locale::En => format!("Imported and applied skin '{display_name}'!"),
    }
}

pub fn fmt_import_zip_error(locale: Locale, msg: &str) -> String {
    match locale {
        Locale::Ko => format!(
            "스킨을 가져올 수 없어요. (.dmskin, .zip, 스킨 폴더, PNG/GIF/JPG/WebP 이미지를 확인해 주세요.)\n\n상세 오류: {msg}"
        ),
        Locale::En => format!(
            "Could not import the skin. (Please check that it is a valid .dmskin, .zip, folder, or PNG/GIF/JPG/WebP image.)\n\nDetails: {msg}"
        ),
    }
}

pub fn fmt_import_conflict_body(locale: Locale, skin_name: &str) -> String {
    match locale {
        Locale::Ko => format!(
            "'{skin_name}' 스킨이 이미 설치되어 있어요.\n\n• [예]: 기존 스킨을 새 파일로 덮어쓰기\n• [아니요]: 새 이름으로 따로 추가\n• [취소]: 가져오기 중단"
        ),
        Locale::En => format!(
            "Skin '{skin_name}' is already installed.\n\n• [Yes]: Overwrite the existing skin\n• [No]: Keep both (save as a new copy)\n• [Cancel]: Cancel import"
        ),
    }
}

pub fn fmt_export_package_success(locale: Locale, path: &str) -> String {
    match locale {
        Locale::Ko => format!("공유 파일 저장 완료: {path}"),
        Locale::En => format!("Exported package: {path}"),
    }
}

pub fn fmt_gallery_applied_status(locale: Locale, name: &str) -> String {
    match locale {
        Locale::Ko => format!("'{name}' 스킨을 바탕화면에 적용했어요!"),
        Locale::En => format!("Applied '{name}' to desktop character!"),
    }
}

pub fn fmt_gallery_added_status(locale: Locale, name: &str) -> String {
    match locale {
        Locale::Ko => format!("'{name}' 캐릭터를 추가했어요!"),
        Locale::En => format!("Added new '{name}' character!"),
    }
}

pub fn fmt_gallery_deleted_status(locale: Locale, name: &str) -> String {
    match locale {
        Locale::Ko => format!("'{name}' 스킨을 삭제했어요."),
        Locale::En => format!("Deleted skin '{name}'."),
    }
}
