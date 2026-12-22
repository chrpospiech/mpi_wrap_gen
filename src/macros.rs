// Copyright 2026 mpi_wrap_gen C. Pospiech
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// File: macros.rs
// Description: ~/tools/Rust/mpi_wrap_gen/src/macros.rs
// Author: Dr. Christoph Pospiech

#[cfg(test)]
mod macro_tests;

/// Helper macro that strips the type information from a parameter declaration string and
/// returns the variable name.
///
/// # Arguments
/// * `declaration` - A string representing the parameter declaration, e.g., "const void* buf".
///
/// # Returns
/// A `Result` containing the extracted variable name, or an error if no name is found.
///
macro_rules! strip_type_info {
    ($declaration:expr) => {{
        let declaration: &str = &$declaration;
        let before_array = declaration
            .split_once('[')
            .map_or(declaration, |(before, _)| before);
        before_array
            .split_whitespace()
            .skip(1)
            .last()
            .map(|name| name.trim_start_matches('*'))
            .filter(|name| !name.is_empty())
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "failed to extract variable name from declaration: {:?}",
                    declaration
                )
            })
    }};
}
pub(crate) use strip_type_info;

/// Macro for extracting the variable name from a parameter declaration string.
/// It takes a name of a variable of type `MpiCallInfo` and a position in the parameter list,
/// and returns the variable name as a reference to str.
///
/// An optional third argument of type XLanguage can be given. If the language
/// is Fortran, the returned variable name is prefixed with `*` (since Fortran
/// MPI calls pass this parameter by reference) and returned as an owned `String`
/// instead of a `&str`.
///
/// # Arguments
/// * `mpi_call_info` - The `MpiCallInfo` instance containing information about the MPI call.
/// * `position` - The position of the parameter in the parameter list.
/// * `xlanguage` - (optional) An expression of type XLanguage.
///
/// # Returns
/// The name of the variable at the specified position, as a `&str` if `xlanguage`
/// is not given, or as a `String` (prefixed with `*` for Fortran) if it is.
/// Returns an error if the position is out of bounds or the declaration has no name.
///
/// # Example
/// ```no_run
/// let call_info: MpiCallInfo = (
///     "Send".to_string(),
///     vec![
///         "const void* buf".to_string(),
///         "int count".to_string(),
///         "MPI_Datatype datatype".to_string(),
///     ],
/// );
/// let variable_name = var_name!(call_info, 1);
/// let variable_name_f = var_name!(call_info, 1, xlanguage);
/// ```
///
macro_rules! var_name {
    ($mpi_call_info:ident, $index:expr) => {{
        let index = $index;
        let declaration = $mpi_call_info.1.get(index).ok_or_else(|| {
            anyhow::anyhow!(
                "argument index {} out of bounds for MPI call {} ({} arguments)",
                index,
                $mpi_call_info.0,
                $mpi_call_info.1.len()
            )
        })?;
        $crate::macros::strip_type_info!(declaration)?
    }};
    ($mpi_call_info:ident, $index:expr, $xlanguage:ident) => {
        if matches!($xlanguage.0, Languages::C) {
            $crate::macros::var_name!($mpi_call_info, $index).to_string()
        } else {
            format!("*{}", $crate::macros::var_name!($mpi_call_info, $index))
        }
    };
}
pub(crate) use var_name;

/// Helper macro for providing a language dependent int type.
///
/// # Arguments
/// * `xlanguage` - An expression of type XLanguage.
///
/// # Returns
/// A string representing the appropriate int type for the given language.
///
/// # Example
/// ```no_run
/// let xlanguage_var = create_xlanguage(Languages::C, 0);
/// let int_type = int_type!(xlanguage_var);
/// ```
macro_rules! int_type {
    ($xlanguage:ident) => {
        if matches!($xlanguage.0, Languages::C) {
            "int"
        } else {
            "MPI_Fint"
        }
    };
}
pub(crate) use int_type;

/// Helper macro for generating C code that calls an MPI function depending
/// on the language specified by XLanguage. The MPI function has one parameter
/// that is queried for some property and a second parameter that receives the result.
/// The name of the MPI function is provided in lowercase letters without the preceding
/// `MPI_` prefix. The correct call name will be constructed by prepending `PMPI_` or
/// `pmpi_` to the provided function name and appending underscores as specified by
/// the Xlanguage parameter.
///
/// # Arguments
/// * `func_name` - The name of the MPI function in lowercase letters without the `MPI_` prefix.
/// * `param1` - The first parameter to the MPI function, typically the one being queried.
/// * `param2` - The second parameter to the MPI function, typically the one receiving the result.
/// * `xlanguage` - An expression of type XLanguage.
///
/// #Returns
/// A string containing the generated C code for calling the appropriate MPI function.
///
macro_rules! mpi_call {
    ($func_name:expr, $param1:expr, $param2:expr, $xlanguage:ident) => {
        if matches!($xlanguage.0, Languages::C) {
            let mut chars = stringify!($func_name).chars();
            format!(
                "PMPI_{}({}, &{});",
                chars
                    .next()
                    .unwrap()
                    .to_uppercase()
                    .chain(chars)
                    .collect::<String>(),
                $param1,
                $param2
            )
        } else {
            format!(
                "MPI_Fint ierror_{param2};\n\
                pmpi_{}{underscores}({}, &{param2}, &ierror_{param2});",
                stringify!($func_name),
                $param1,
                param2 = $param2,
                underscores = $xlanguage.1
            )
        }
    };
    // The second arm combines a variable declaration for param2 and an MPI call for
    // the given parameters.
    ($func_name:expr, $param1:expr, to_be_declared:$param2:expr, $xlanguage:ident) => {
        format!(
            "{int_type} {var};\n\
            {mpi_call}",
            int_type = $crate::macros::int_type!($xlanguage),
            var = $param2,
            mpi_call = $crate::macros::mpi_call!($func_name, $param1, $param2, $xlanguage)
        )
    };
    // The third arm handles the case where $param1 is actually an array parameter. It will be used
    // to handle the MPI_Datatype arrays in MPI functions like MPI_Alltoallw. As Fortran passes
    // arguments by reference, the macro needs to handle the array indexing appropriately for
    // Fortran. The Fortran part also is enclosed in braces to ensure proper scoping in the
    // generated code.
    ($func_name:expr, $param1:expr, $array_inx:expr, $param2:expr, $xlanguage:ident) => {
        if matches!($xlanguage.0, Languages::C) {
            let param1 = format!("{}[{}]", $param1, $array_inx);
            $crate::macros::mpi_call!($func_name, param1, $param2, $xlanguage)
        } else {
            let param1 = format!("{} + {}", $param1, $array_inx);
            format!(
                "{{\n{}\n}}",
                $crate::macros::mpi_call!($func_name, param1, $param2, $xlanguage)
            )
        }
    };
}
pub(crate) use mpi_call;

/// Macro for creating a C code snippet to compute MPI message size.
/// The first argument specifies how the message size variable should be declared
/// or updated in the generated C code. It is a string expression, typically
/// some thing like `"int message_size = "` or `"message_size += "`.
/// The last argument is an expression of type XLanguage.
///
/// There are five forms:
/// * `mess_size!(decl_or_update, count, datatype, xlanguage)` - `count` and
///   `datatype` are expressions evaluating to the variable names of the count
///   and datatype parameters, respectively.
/// * `mess_size!(decl_or_update, mpi_call_info, count_inx, datatype_inx:datatype_inx, xlanguage)` -
///   `count` and `datatype` variable names are extracted from `mpi_call_info`
///   via [`var_name!`] using the given argument indices. The literal token
///   `datatype_inx:` is required to disambiguate the two index expressions.
/// * `mess_size!(decl_or_update, mpi_call_info, array_length, count_array_inx:count_array_inx,
///   datatype_inx:datatype_inx, correction, xlanguage)` - The variable name extracted via
///   [`var_name!`] for the count point to an array of length `array_length`.
///   The `correction` expression is used to adjust which array elements are accessed.
/// * `mess_size!(decl_or_update, mpi_call_info, count_array_inx:count_array_inx,
///   datatype_inx:datatype_inx, xlanguage)` - a specialized version of the previous form
///   where `correction` and `array_length` are determined from a previous call to macro
///   `comm_partners `.
/// * `mess_size!(decl_or_update, mpi_call_info, count_array_inx:count_array_inx,
///   datatype_array_inx:datatype_array_inx, xlanguage)` - Same as the previous specialized
///   form, but with datatype array instead of a single datatype.
///
/// # Arguments
/// * `decl_or_update` - A string specifying how the message size variable
///   should be declared or updated.
/// * `count` - An expression evaluating to the variable name of the count parameter.
/// * `datatype` - An expression evaluating to the variable name of the datatype parameter.
/// * `mpi_call_info` - A [`MpiCallInfo`](crate::mpi_calls::MpiCallInfo) identifier to
///   extract `count` and `datatype` variable names from, by argument index.
/// * `count_inx` - The argument index of the count parameter in `mpi_call_info`.
/// * `datatype_inx` - The argument index of the datatype parameter in `mpi_call_info`.
/// * `xlanguage` - An expression of type XLanguage.
///
/// # Returns
/// A `Result<String>` containing the generated C code snippet for computing the MPI message size.
///
/// # Example
/// ```no_run
/// let decl_or_update = "int message_size = ";
/// let count_var = "count";
/// let datatype_var = "datatype";
/// let xlanguage_var = create_xlanguage(Languages::C, 0);
/// let code = mess_size!(decl_or_update, count_var, datatype_var, xlanguage_var);
/// ```
///
macro_rules! mess_size {
    // Count and datatype based message size computation for MPI calls.
    ($decl_or_update:expr, $count:expr, $datatype:expr, $xlanguage:ident) => {
        Ok::<String, anyhow::Error>(format!(
            "{int_type} {type}_size;\n\
             {mpi_call}\n\
             {} (MPI_Count) {count} * {type}_size;",
            $decl_or_update,
            int_type = $crate::macros::int_type!($xlanguage),
            mpi_call = $crate::macros::mpi_call!(
                type_size,
                $datatype,
                format!("{}_size", $datatype),
                $xlanguage
            ),
            count = if matches!($xlanguage.0, Languages::C) {
                $count.to_string()
            } else {
                format!("*{}", $count)
            },
            type = $datatype
        ))
    };
    // Count and datatype are extracted from $mpi_call_info
    ($decl_or_update:expr, $mpi_call_info:ident,
        $count_inx:expr, datatype_inx:$datatype_inx:expr,
        $xlanguage:ident) => {
        $crate::macros::mess_size!(
            $decl_or_update,
            $crate::macros::var_name!($mpi_call_info, $count_inx),
            $crate::macros::var_name!($mpi_call_info, $datatype_inx),
            $xlanguage
        )
    };
    // Count is no longer a scalar value but the variable is a pointer
    // to an array of counts. We additionally specify the index of the
    // of the count array in `mpi_call_info`, the `array_length` and `correction`.
    // The `correction` expression is used to adjust which array elements are accessed.
    ($decl_or_update:expr, $mpi_call_info:ident, $array_length:expr,
        count_array_inx:$count_inx:expr, $datatype_inx:expr,
        correction:$correction:expr, $xlanguage:ident) => {{
            let count = $crate::macros::var_name!($mpi_call_info, $count_inx);
            let datatype = $crate::macros::var_name!($mpi_call_info, $datatype_inx);
        Ok::<String, anyhow::Error>(format!(
            "MPI_Count total_count = 0;\n\
             for (int i = 0; i < {array_length}; i++) {{\n\
                total_count += {count}[i];\n\
             }}\n\
             {correction}\
             {int_type} {type}_size;\n\
             {mpi_call}\n\
             {} (MPI_Count) total_count * {type}_size;",
            $decl_or_update,
            correction = $correction,
            array_length = $array_length,
            int_type = $crate::macros::int_type!($xlanguage),
            mpi_call = $crate::macros::mpi_call!(
                type_size,
                datatype,
                format!("{}_size", datatype),
                $xlanguage
            ),
            count = count,
            type = datatype
        ))

    }};
    // Count is no longer a scalar value but the variable is a pointer
    // to an array of counts. This code snippet assumes that an earlier call
    // to macro `comm_partners` has computed `remote_size`, `is_intercomm`,
    // and `my_rank`.
    ($decl_or_update:expr, $mpi_call_info:ident,
        count_array_inx:$count_inx:expr, datatype_inx:$datatype_inx:expr,
        $xlanguage:ident) => {{
            let correction = format!("if (!is_intercomm) {{\n\
                total_count += {count}[remote_size];\n\
                total_count -= {count}[my_rank];\n\
             }}\n", count = $crate::macros::var_name!($mpi_call_info, $count_inx));
            $crate::macros::mess_size!(
                $decl_or_update,
                $mpi_call_info,
                "remote_size",
                count_array_inx:$count_inx,
                $datatype_inx,
                correction:correction,
                $xlanguage
            )
    }};
    // Both count and datatype are no longer scalar values; they are pointers
    // to arrays of counts and datatypes. This code snippet assumes that an earlier call
    // to macro `comm_partners` has computed `remote_size`, `is_intercomm`, and `my_rank`.
    ($decl_or_update:expr, $mpi_call_info:ident,
        count_array_inx:$count_inx:expr, datatype_array_inx:$datatype_inx:expr,
        $xlanguage:ident) => {{
            let datatype = $crate::macros::var_name!($mpi_call_info, $datatype_inx);
            let count = $crate::macros::var_name!($mpi_call_info, $count_inx);
        Ok::<String, anyhow::Error>(format!(
            "{} 0;\n\
             {int_type} {type}_size;\n\
             for (int i = 0; i < remote_size; i++) {{\n\
                {mpi_call_1}\n\
                message_size += {count}[i] * {type}_size;\n\
             }}\n\
             if (!is_intercomm) {{\n\
                {mpi_call_2}\n\
                message_size += {count}[remote_size] * {type}_size;\n\
                {mpi_call_3}\n\
                message_size -= {count}[my_rank] * {type}_size;\n\
             }}",
            $decl_or_update,
            int_type = $crate::macros::int_type!($xlanguage),
            mpi_call_1 = $crate::macros::mpi_call!(
                type_size,
                datatype, "i",
                format!("{}_size", datatype),
                $xlanguage
            ),
            mpi_call_2 = $crate::macros::mpi_call!(
                type_size,
                datatype, "remote_size",
                format!("{}_size", datatype),
                $xlanguage
            ),
            mpi_call_3 = $crate::macros::mpi_call!(
                type_size,
                datatype, "my_rank",
                format!("{}_size", datatype),
                $xlanguage
            ),
            count = format!("({}) {}", "MPI_Count", count),
            type = datatype
        ))
    }};
}
pub(crate) use mess_size;

/// Macro for creating a C code snippet for determining the number of communication partners
/// other than itself in an MPI call with a one to many or many to many communication pattern.
/// There are two arms of this macro: One involving a root process and another for general
/// cases without a root. Other than the index for the root process in one arm, the macro
/// also requires the index of the communicator within the MPI call arguments. Additionally,
/// it takes a [`MpiCallInfo`](crate::mpi_calls::MpiCallInfo) identifier. It also takes the
/// target programming language of the call API as an argument.
/// The code snippet generated by this macro will first check whether the communicator is
/// an inter-communicator or intra-communicator and then determine the number of
/// communication partners accordingly. The value is assigned to a variable `remote_size`
/// representing the number of communication partners. The code snippet also sets integer
/// variables `is_intercomm` and `is_root` to indicate whether the communicator is an
/// inter-communicator and whether the process is the root, respectively. Finally,
/// the code snippet will also set a variable `my_rank` to the rank in the local
/// group.
///
///
/// # Arguments
/// * `call_info` - Information about the MPI call.
/// * `root_inx`  - Index of the root process in the MPI call arguments.
/// * `comm_inx`  - Index of the communicator in the MPI call arguments.
/// * `xlanguage` - A tuple containing the target programming language and\
///   the underscore string for Fortran calls.
///
/// # Returns
/// A `Result` containing the generated C code as a `String` if successful.
macro_rules! comm_partners {
    ( $mpi_call_info:ident, root_inx:$root_inx:expr,
        comm_inx:$comm_inx:expr, $xlanguage:ident) => {{
        let root = $crate::macros::var_name!($mpi_call_info, $root_inx, $xlanguage);
        Ok::<String, anyhow::Error>(format!(
            "{int_type} remote_size = 0;\n\
                {int_type} my_rank = 0;\n\
                {int_type} is_root = 0;\n\
                {int_type} is_intercomm;\n\
                {comm_test_inter}\n\
                if (is_intercomm) {{\n\
                if ({root} == MPI_ROOT) {{\n\
                {comm_remote_size}\n\
                is_root = 1;\n\
                }} else if ({root} != MPI_PROC_NULL) {{\n\
                remote_size = 1;\n\
                }}\n\
                // End of inter-communicator code\n\
                }} else {{\n\
                // Intra-communicator code\n\
                {comm_rank}\n\
                if (my_rank == {root}) {{\n\
                {comm_size}\n\
                remote_size -= 1;\n\
                is_root = 1;\n\
                }} else {{\n\
                remote_size = 1;\n\
                }}\n\
                }}\n\
                // End of intra-communicator code",
            int_type = $crate::macros::int_type!($xlanguage),
            comm_test_inter = $crate::macros::mpi_call!(
                comm_test_inter,
                $crate::macros::var_name!($mpi_call_info, $comm_inx),
                "is_intercomm",
                $xlanguage
            ),
            comm_remote_size = $crate::macros::mpi_call!(
                comm_remote_size,
                $crate::macros::var_name!($mpi_call_info, $comm_inx),
                "remote_size",
                $xlanguage
            ),
            comm_rank = $crate::macros::mpi_call!(
                comm_rank,
                $crate::macros::var_name!($mpi_call_info, $comm_inx),
                "my_rank",
                $xlanguage
            ),
            comm_size = $crate::macros::mpi_call!(
                comm_size,
                $crate::macros::var_name!($mpi_call_info, $comm_inx),
                "remote_size",
                $xlanguage
            ),
            root = root,
        ))
    }};
    ( $mpi_call_info:ident, comm_inx:$comm_inx:expr, $xlanguage:ident) => {
        Ok::<String, anyhow::Error>(format!(
            "{int_type} remote_size = 0;\n\
                {int_type} my_rank = 0;\n\
                {int_type} is_intercomm;\n\
                {comm_test_inter}\n\
                if (is_intercomm) {{\n\
                {comm_remote_size}\n\
                // End of inter-communicator code\n\
                }} else {{\n\
                // Intra-communicator code\n\
                {comm_rank}\n\
                {comm_size}\n\
                remote_size -= 1;\n\
                }}\n\
                // End of intra-communicator code",
            int_type = $crate::macros::int_type!($xlanguage),
            comm_test_inter = $crate::macros::mpi_call!(
                comm_test_inter,
                $crate::macros::var_name!($mpi_call_info, $comm_inx),
                "is_intercomm",
                $xlanguage
            ),
            comm_remote_size = $crate::macros::mpi_call!(
                comm_remote_size,
                $crate::macros::var_name!($mpi_call_info, $comm_inx),
                "remote_size",
                $xlanguage
            ),
            comm_rank = $crate::macros::mpi_call!(
                comm_rank,
                $crate::macros::var_name!($mpi_call_info, $comm_inx),
                "my_rank",
                $xlanguage
            ),
            comm_size = $crate::macros::mpi_call!(
                comm_size,
                $crate::macros::var_name!($mpi_call_info, $comm_inx),
                "remote_size",
                $xlanguage
            ),
        ))
    };
}
pub(crate) use comm_partners;

/// Macro creating a C code snippet for computing the message size in MPI
/// collective communication operations with a root process.
/// This macro first calls macrocomm_partners to determine the type of the
/// MPI communicator (intra- or inter-communicator), whether the current process
/// is the root, and the size of the remote group. From these data and the messages
/// sizes for the root and remote processes, it computes the total message size.
///
/// # Arguments
/// * `$mpi_call_info` - Information about the MPI call.
/// * `$comm_inx`      - Index of the communicator argument.
/// * `$root_inx`      - Index of the root argument.
/// * `$root_size`     - Code snippet to compute the size of the root message.
/// * `$remote_size`   - Code snippet to compute the size of the remote message.
/// * `$xlanguage`     - Target language information.
///
macro_rules! one_to_many_mess_size {
    ($mpi_call_info:ident, root_inx:$root_inx:expr,
        comm_inx:$comm_inx:expr, root_size:$root_size:expr,
        remote_size:$remote_size:expr, $xlanguage:ident) => {
        {
        let comm_part: anyhow::Result<String> = $crate::macros::comm_partners!(
        $mpi_call_info,
        root_inx: $root_inx,
        comm_inx: $comm_inx,
        $xlanguage
        );
        Ok(format!(
            "{}\n\
            MPI_Count message_size = 0;\n\
            if (is_root) {{\n\
            {}\n\
            }} else if (remote_size > 0) {{\n\
            {}\n\
            }}",
            comm_part?, $root_size, $remote_size
        ))
        }
    };
}
pub(crate) use one_to_many_mess_size;
