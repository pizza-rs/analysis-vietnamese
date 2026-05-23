//! Embedded Vietnamese compound word dictionary.
//!
//! Contains common multi-syllable Vietnamese words used by the forward maximum
//! matching tokenizer. Single-syllable words don't need dictionary lookup since
//! they're naturally space-delimited.
//!
//! The dictionary is loaded once into a `HashSet` on first access.

use alloc::string::String;
use hashbrown::HashSet;
use once_cell::sync::Lazy;

/// Maximum number of syllables to consider in a compound word.
pub const MAX_COMPOUND_LEN: usize = 4;

/// The compiled dictionary as a `HashSet` for O(1) lookup.
pub static DICTIONARY: Lazy<HashSet<String>> = Lazy::new(|| {
    COMPOUND_WORDS
        .iter()
        .map(|w| w.to_lowercase())
        .collect()
});

/// Common Vietnamese multi-syllable compound words.
///
/// Curated from Vietnamese linguistic resources covering everyday vocabulary,
/// government, education, healthcare, geography, and common expressions.
/// This list intentionally covers the most frequent compounds; rare or
/// domain-specific terms rely on syllable-level tokenization as fallback.
static COMPOUND_WORDS: &[&str] = &[
    // ── People & Relationships ──────────────────────────────────────────
    "cha mẹ",       // parents
    "con gái",      // daughter
    "con trai",     // son
    "anh em",       // siblings
    "bạn bè",       // friends
    "vợ chồng",     // husband and wife
    "ông bà",       // grandparents
    "anh chị",      // older siblings
    "con cái",      // children (general)
    "bà ngoại",     // maternal grandmother
    "ông ngoại",    // maternal grandfather
    "bà nội",       // paternal grandmother
    "ông nội",      // paternal grandfather
    "cháu gái",     // granddaughter / niece
    "cháu trai",    // grandson / nephew
    "họ hàng",      // relatives
    "gia đình",     // family
    "bạn gái",      // girlfriend
    "bạn trai",     // boyfriend
    "người yêu",    // lover
    "người lớn",    // adult
    "trẻ em",       // children
    "thanh niên",   // youth
    "phụ nữ",       // women
    "đàn ông",      // men
    "con người",    // human / person
    "dân tộc",      // ethnic group

    // ── Education ────────────────────────────────────────────────────────
    "sinh viên",    // university student
    "học sinh",     // student (school)
    "giáo viên",    // teacher
    "giáo sư",      // professor
    "trường học",   // school
    "đại học",      // university
    "tiểu học",     // primary school
    "trung học",    // secondary school
    "cao đẳng",     // college
    "thạc sĩ",     // master's degree
    "tiến sĩ",     // doctorate
    "cử nhân",      // bachelor's degree
    "giáo dục",     // education
    "học viện",     // academy / institute
    "lớp học",      // classroom
    "bài học",      // lesson
    "bài tập",      // exercise / homework
    "kiến thức",    // knowledge
    "nghiên cứu",   // research
    "luận văn",     // thesis

    // ── Government & Politics ────────────────────────────────────────────
    "chính phủ",    // government
    "quốc hội",     // national assembly
    "chủ tịch",     // chairman / president
    "thủ tướng",    // prime minister
    "bộ trưởng",    // minister
    "tổng thống",   // president
    "quốc gia",     // nation
    "nhà nước",     // state
    "cộng hòa",     // republic
    "xã hội",       // society
    "dân chủ",      // democracy
    "chính trị",    // politics
    "chính sách",   // policy
    "pháp luật",    // law
    "hiến pháp",    // constitution
    "công dân",     // citizen
    "đảng viên",    // party member
    "cán bộ",       // cadre / official
    "lãnh đạo",     // leader / leadership
    "cách mạng",    // revolution
    "tổ chức",      // organization
    "hội đồng",     // council
    "ủy ban",       // committee
    "đại biểu",     // representative / delegate
    "cơ quan",      // agency / organ

    // ── Healthcare ───────────────────────────────────────────────────────
    "bệnh viện",    // hospital
    "bác sĩ",       // doctor
    "bệnh nhân",    // patient
    "sức khỏe",     // health
    "thuốc men",    // medicine
    "y tế",         // healthcare
    "phòng khám",   // clinic
    "điều trị",     // treatment
    "phẫu thuật",   // surgery
    "cấp cứu",      // emergency
    "dược phẩm",    // pharmaceutical
    "bảo hiểm",     // insurance
    "dịch bệnh",    // epidemic
    "triệu chứng",  // symptom
    "chẩn đoán",    // diagnosis
    "xét nghiệm",   // test / examination
    "tiêm chủng",   // vaccination

    // ── Economy & Business ───────────────────────────────────────────────
    "kinh tế",      // economy
    "tài chính",    // finance
    "ngân hàng",    // bank
    "thị trường",   // market
    "doanh nghiệp", // enterprise
    "công ty",      // company
    "đầu tư",       // investment
    "thương mại",   // commerce / trade
    "xuất khẩu",    // export
    "nhập khẩu",    // import
    "sản xuất",     // production
    "tiêu dùng",    // consumption
    "thu nhập",     // income
    "lợi nhuận",    // profit
    "cổ phiếu",     // stock / share
    "bất động sản", // real estate (3 syllables)
    "thuế thu nhập", // income tax (3 syllables)
    "lãi suất",     // interest rate
    "giá cả",       // price
    "hàng hóa",     // goods / commodity
    "ngoại tệ",     // foreign currency
    "tín dụng",     // credit
    "chứng khoán",  // securities / stock market
    "mua bán",      // buying and selling
    "lao động",     // labor
    "việc làm",     // employment / job
    "lương bổng",   // salary
    "công nhân",    // worker
    "nông dân",     // farmer
    "tư nhân",      // private

    // ── Technology ───────────────────────────────────────────────────────
    "máy tính",     // computer
    "điện thoại",   // telephone
    "phần mềm",     // software
    "phần cứng",    // hardware
    "trí tuệ",     // intelligence
    "trí tuệ nhân tạo", // artificial intelligence (4 syllables)
    "mạng xã hội",  // social network (3 syllables)
    "dữ liệu",     // data
    "thông tin",    // information
    "công nghệ",    // technology
    "kỹ thuật",     // technique / engineering
    "ứng dụng",     // application
    "thiết bị",     // device / equipment
    "hệ thống",     // system
    "trang web",    // website
    "truyền thông", // media / communication
    "kết nối",      // connection
    "bảo mật",      // security
    "cơ sở dữ liệu", // database (4 syllables)
    "trực tuyến",   // online
    "ngoại tuyến",  // offline
    "lập trình",    // programming
    "thuật toán",   // algorithm

    // ── Geography & Places ───────────────────────────────────────────────
    "thành phố",    // city
    "thủ đô",       // capital
    "nông thôn",    // countryside
    "miền bắc",     // northern region
    "miền nam",     // southern region
    "miền trung",   // central region
    "đồng bằng",    // plain / delta
    "sông ngòi",    // rivers
    "biển cả",      // sea / ocean
    "đất nước",     // country / homeland
    "lãnh thổ",     // territory
    "biên giới",    // border
    "quốc tế",      // international
    "khu vực",      // area / region
    "địa phương",   // local
    "huyện",        // district (single but common)
    "tỉnh thành",   // provinces and cities

    // ── Vietnamese place names ──────────────────────────────────────────
    "hà nội",       // Hanoi
    "hồ chí minh",  // Ho Chi Minh (City)
    "đà nẵng",      // Da Nang
    "hải phòng",    // Hai Phong
    "cần thơ",      // Can Tho
    "nha trang",    // Nha Trang
    "đà lạt",       // Da Lat
    "huế",          // Hue (single syllable but accented)
    "vũng tàu",     // Vung Tau
    "phú quốc",     // Phu Quoc
    "quảng ninh",   // Quang Ninh
    "hạ long",      // Ha Long
    "việt nam",     // Vietnam
    "sài gòn",      // Saigon
    "mê kông",      // Mekong

    // ── Nature & Environment ─────────────────────────────────────────────
    "thiên nhiên",  // nature
    "môi trường",   // environment
    "khí hậu",      // climate
    "thời tiết",    // weather
    "động vật",     // animal
    "thực vật",     // plant
    "rừng rậm",     // dense forest
    "sa mạc",       // desert
    "núi non",      // mountains
    "đại dương",    // ocean
    "nhiệt đới",    // tropical
    "ô nhiễm",      // pollution
    "biến đổi khí hậu", // climate change (4 syllables)
    "năng lượng",   // energy
    "tài nguyên",   // resource

    // ── Food & Daily Life ────────────────────────────────────────────────
    "nhà hàng",     // restaurant
    "khách sạn",    // hotel
    "sân bay",      // airport
    "bến xe",       // bus station
    "nhà ga",       // train station
    "chợ búa",      // market (informal)
    "siêu thị",     // supermarket
    "cửa hàng",     // shop / store
    "ăn uống",      // eating and drinking
    "thực phẩm",    // food / foodstuff
    "đồ uống",      // beverage
    "bữa ăn",       // meal
    "nấu ăn",       // cooking
    "hoa quả",      // fruit
    "rau củ",       // vegetables
    "thịt bò",      // beef
    "thịt gà",      // chicken
    "thịt lợn",     // pork
    "cơm phở",      // rice and pho
    "ẩm thực",      // cuisine / gastronomy

    // ── Culture & Arts ───────────────────────────────────────────────────
    "văn hóa",      // culture
    "nghệ thuật",   // art
    "âm nhạc",      // music
    "điện ảnh",     // cinema
    "văn học",      // literature
    "lịch sử",     // history
    "truyền thống", // tradition
    "phong tục",    // custom
    "tôn giáo",     // religion
    "chùa chiền",   // temples / pagodas
    "di sản",       // heritage
    "bảo tàng",     // museum
    "thư viện",     // library
    "sân khấu",     // stage / theater
    "hội họa",      // painting
    "nhiếp ảnh",    // photography
    "kiến trúc",    // architecture

    // ── Law & Justice ────────────────────────────────────────────────────
    "tòa án",       // court
    "luật sư",      // lawyer
    "công an",      // police
    "tội phạm",     // crime / criminal
    "xét xử",       // trial
    "bản án",       // verdict / sentence
    "nhà tù",       // prison
    "quân đội",     // military / army
    "an ninh",      // security
    "quốc phòng",   // national defense
    "chiến tranh",  // war
    "hòa bình",     // peace

    // ── Transportation ───────────────────────────────────────────────────
    "ô tô",         // car
    "xe máy",       // motorcycle
    "xe buýt",      // bus
    "xe đạp",       // bicycle
    "tàu hỏa",     // train
    "máy bay",      // airplane
    "tàu thuyền",   // boat / ship
    "giao thông",   // traffic / transportation
    "đường bộ",     // road
    "đường sắt",    // railway
    "đường hàng không", // airway (3 syllables)

    // ── Abstract & Common Expressions ────────────────────────────────────
    "ý kiến",       // opinion
    "vấn đề",       // problem / issue
    "giải pháp",    // solution
    "mục đích",     // purpose / goal
    "kết quả",      // result
    "nguyên nhân",  // cause / reason
    "ảnh hưởng",    // influence / impact
    "phát triển",   // development
    "thay đổi",     // change
    "cải cách",     // reform
    "tiến bộ",      // progress
    "thành công",   // success
    "thất bại",     // failure
    "kinh nghiệm",  // experience
    "cơ hội",       // opportunity
    "thách thức",   // challenge
    "trách nhiệm",  // responsibility
    "quyền lợi",    // rights / benefits
    "nghĩa vụ",     // duty / obligation
    "tình hình",    // situation
    "tình trạng",   // condition / status
    "hoàn cảnh",    // circumstances
    "điều kiện",    // condition / requirement
    "khả năng",     // ability / possibility
    "năng lực",     // capacity / capability
    "phương pháp",  // method
    "biện pháp",    // measure
    "chương trình", // program
    "kế hoạch",     // plan
    "dự án",        // project
    "hoạt động",    // activity
    "cuộc sống",    // life
    "cuộc đời",     // lifetime
    "tương lai",    // future
    "quá khứ",      // past
    "hiện tại",     // present
    "thực tế",      // reality
    "lý thuyết",    // theory
    "thực hành",    // practice
    "thí nghiệm",  // experiment
    "phân tích",    // analysis
    "đánh giá",     // evaluation
    "nhận xét",     // comment / assessment
    "quan điểm",    // viewpoint
    "thái độ",      // attitude
    "hành vi",      // behavior
    "quy trình",    // process
    "quy định",     // regulation
    "tiêu chuẩn",   // standard
    "chất lượng",   // quality
    "số lượng",     // quantity
    "mức độ",       // level / degree

    // ── Sports ───────────────────────────────────────────────────────────
    "bóng đá",      // football / soccer
    "bóng rổ",      // basketball
    "bóng chuyền",  // volleyball
    "bóng bàn",     // table tennis
    "cầu lông",     // badminton
    "thể thao",     // sports
    "vận động viên", // athlete (3 syllables)
    "huấn luyện viên", // coach (3 syllables)
    "thi đấu",      // compete
    "giải đấu",     // tournament

    // ── Housing & Construction ───────────────────────────────────────────
    "nhà cửa",      // house / housing
    "căn hộ",       // apartment
    "phòng ngủ",    // bedroom
    "phòng khách",  // living room
    "nhà bếp",      // kitchen
    "xây dựng",     // construction
    "công trình",   // construction project
    "đô thị",       // urban
    "khu dân cư",   // residential area (3 syllables)
    "cơ sở hạ tầng", // infrastructure (4 syllables)

    // ── Media & Communication ────────────────────────────────────────────
    "báo chí",      // press / journalism
    "truyền hình",  // television
    "phát thanh",   // radio / broadcast
    "tạp chí",      // magazine
    "tin tức",      // news
    "bản tin",      // news bulletin
    "phóng viên",   // reporter / journalist
    "quảng cáo",    // advertisement
    "mạng lưới",    // network
    "xuất bản",     // publishing

    // ── Emotions & States ────────────────────────────────────────────────
    "hạnh phúc",    // happiness
    "đau khổ",      // suffering
    "tình yêu",     // love
    "hy vọng",      // hope
    "lo lắng",      // worry
    "sợ hãi",       // fear
    "tức giận",     // anger
    "buồn bã",      // sadness
    "vui vẻ",       // joyful
    "tự hào",       // pride
    "xấu hổ",       // shame
    "cảm xúc",      // emotion

    // ── Time ─────────────────────────────────────────────────────────────
    "hôm nay",      // today
    "hôm qua",      // yesterday
    "ngày mai",     // tomorrow
    "tuần trước",   // last week
    "tuần sau",     // next week
    "tháng trước",  // last month
    "tháng sau",    // next month
    "năm ngoái",    // last year
    "năm sau",      // next year
    "bây giờ",      // now
    "lúc này",      // at this time
    "ban đêm",      // nighttime
    "ban ngày",     // daytime
    "sáng sớm",     // early morning
    "buổi chiều",   // afternoon
    "buổi tối",     // evening
    "cuối tuần",    // weekend
    "hàng ngày",    // daily
    "thường xuyên", // frequently
];
