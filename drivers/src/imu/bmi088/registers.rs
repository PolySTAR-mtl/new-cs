// Pour plus d'informations sur le BMI088, veuillez consulter la fiche technique officielle du capteur.
// For more information on the BMI088, please refer to the official sensor datasheet.
// BMI088 datasheet: https://www.bosch-sensortec.com/media/boschsensortec/downloads/datasheets/bst-bmi088-ds001.pdf

// Accelerometer registers
pub const ACC_CHIP_ID: u8 = 0x00;
pub const ACC_ERR_REG: u8 = 0x02;
pub const ACC_STATUS: u8 = 0x03;
pub const ACC_X_LSB: u8 = 0x12;
pub const ACC_X_MSB: u8 = 0x13;
pub const ACC_Y_LSB: u8 = 0x14;
pub const ACC_Y_MSB: u8 = 0x15;
pub const ACC_Z_LSB: u8 = 0x16;
pub const ACC_Z_MSB: u8 = 0x17;
pub const ACC_SENSORTIME_0: u8 = 0x18;
pub const ACC_SENSORTIME_1: u8 = 0x19;
pub const ACC_SENSORTIME_2: u8 = 0x1A;
pub const ACC_INT_STAT_1: u8 = 0x1D; // Interrupt status register 1
pub const ACC_TEMP_MSB: u8 = 0x22; // Temperature MSB register
pub const ACC_TEMP_LSB: u8 = 0x23; // Temperature LSB register
pub const ACC_FIFO_LENGTH_0: u8 = 0x24;
pub const ACC_FIFO_LENGTH_1: u8 = 0x25;
pub const ACC_FIFO_DATA: u8 = 0x26;
pub const ACC_CONF: u8 = 0x40;
pub const ACC_RANGE: u8 = 0x41;
pub const ACC_FIFO_DOWNS: u8 = 0x45;
pub const ACC_FIFO_WTM_0: u8 = 0x46; // FIFO watermark 0
pub const ACC_FIFO_WTM_1: u8 = 0x47; // FIFO watermark 1
pub const ACC_FIFO_CONFIG_0: u8 = 0x48;
pub const ACC_FIFO_CONFIG_1: u8 = 0x49;
pub const ACC_INT1_IO_CTRL: u8 = 0x53;
pub const ACC_INT2_IO_CTRL: u8 = 0x54;
pub const ACC_INT_MAP_DATA: u8 = 0x58;
pub const ACC_SELF_TEST: u8 = 0x6D;
pub const ACC_PWR_CONF: u8 = 0x7C;
pub const ACC_PWR_CTRL: u8 = 0x7D;
pub const ACC_SOFTRESET: u8 = 0x7E;

// Gyroscope registers
pub const GYRO_CHIP_ID: u8 = 0x00;
pub const GYRO_RATE_X_LSB: u8 = 0x02;
pub const GYRO_RATE_X_MSB: u8 = 0x03;
pub const GYRO_RATE_Y_LSB: u8 = 0x04;
pub const GYRO_RATE_Y_MSB: u8 = 0x05;
pub const GYRO_RATE_Z_LSB: u8 = 0x06;
pub const GYRO_RATE_Z_MSB: u8 = 0x07;
pub const GYRO_INT_STAT_1: u8 = 0x0A;
pub const GYRO_FIFO_STATUS: u8 = 0x0E;
pub const GYRO_RANGE: u8 = 0x0F;
pub const GYRO_BANDWIDTH: u8 = 0x10;
pub const GYRO_LPM1: u8 = 0x11;
pub const GYRO_SOFTRESET: u8 = 0x14;
pub const GYRO_INT_CTRL: u8 = 0x15;
pub const GYRO_INT3_INT4_IO_CONF: u8 = 0x16;
pub const GYRO_INT3_INT4_IO_MAP: u8 = 0x18;
pub const GYRO_FIFO_WM_EN: u8 = 0x1E;
pub const GYRO_FIFO_EXT_INT_S: u8 = 0x34;
pub const GYRO_SELF_TEST: u8 = 0x3C;
pub const GYRO_FIFO_CONFIG_0: u8 = 0x3D;
pub const GYRO_FIFO_CONFIG_1: u8 = 0x3E;
pub const GYRO_FIFO_DATA: u8 = 0x3F;
